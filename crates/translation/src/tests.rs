use super::*;
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
};

const MODEL: &str = "example:latest";
const SAMPLE: &str = "Does the queue preserve FIFO order?";

fn fixtures() -> Vec<Value> {
    vec![
        json!({"cloud":{"disabled":true}}),
        json!({"models":[{"model":MODEL,"name":MODEL,"size":12345}]}),
        json!({"model_info":{"general.architecture":"example"},"capabilities":["completion"]}),
        json!({"model":MODEL,"response":" Сохраняет ли очередь порядок FIFO? ","done":true,"done_reason":"stop"}),
    ]
}

// Each test owns a fresh ephemeral loopback port. No external daemon required.
fn run(responses: Vec<Value>, target: &str) -> Result<String, String> {
    serve(responses, target, false, |port| {
        translate_at(port, "example", SAMPLE, target)
    })
}

fn serve<T>(responses: Vec<Value>, target: &str, rewrite: bool, call: impl FnOnce(u16) -> T) -> T {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let lang = if target == "en" { "English" } else { "Russian" };
    let server = thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        for (i, response) in responses.into_iter().enumerate() {
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            let mut socket = loop {
                if let Ok((socket, _)) = listener.accept() {
                    break socket;
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "request missing at step {i}"
                );
                thread::sleep(Duration::from_millis(2));
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut reader = BufReader::new(&socket);
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            assert!(first.starts_with(
                [
                    "GET /api/status ",
                    "GET /api/tags ",
                    "POST /api/show ",
                    "POST /api/generate "
                ][i]
            ));
            let mut size = 0;
            loop {
                let mut header = String::new();
                assert_ne!(reader.read_line(&mut header).unwrap(), 0);
                if header == "\r\n" {
                    break;
                }
                if let Some(len) = header.to_ascii_lowercase().strip_prefix("content-length: ") {
                    size = len.trim().parse().unwrap();
                }
            }
            let mut bytes = vec![0; size];
            reader.read_exact(&mut bytes).unwrap();
            match i {
                0 | 1 => assert!(bytes.is_empty()),
                2 => assert_eq!(
                    serde_json::from_slice::<Value>(&bytes).unwrap(),
                    json!({"model":MODEL})
                ),
                _ => {
                    let body: Value = serde_json::from_slice(&bytes).unwrap();
                    assert_eq!(body["model"], MODEL);
                    assert_eq!(body["prompt"], SAMPLE);
                    assert_eq!(body["stream"], false);
                    assert_eq!(body["format"].is_object(), rewrite);
                    assert!(body["system"].as_str().unwrap().contains(lang));
                }
            }
            let status = if response.is_null() {
                "307 Temporary Redirect"
            } else {
                "200 OK"
            };
            let body = response.to_string();
            write!(
                socket,
                "HTTP/1.1 {status}\r\nLocation: /forbidden\r\n\
                 Content-Type: application/json\r\nConnection: close\r\n\
                 Content-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    let result = call(port);
    server.join().unwrap();
    result
}

#[test]
fn both_languages_and_default_tag() {
    assert_eq!(
        run(fixtures(), "ru").unwrap(),
        "Сохраняет ли очередь порядок FIFO?"
    );
    let mut english = fixtures();
    english[3]["response"] = json!(SAMPLE);
    assert_eq!(run(english, "en").unwrap(), SAMPLE);
}

#[test]
fn refuses_invalid_inputs_before_connecting() {
    for id in [
        "",
        "sample:cloud",
        "sample:1B-CLOUD",
        "../x",
        "http://localhost",
        "a:",
        "a:b:c",
    ] {
        assert_eq!(translate_at(0, id, SAMPLE, "ru").unwrap_err(), BAD_MODEL);
    }
    assert!(translate_at(0, MODEL, SAMPLE, "fr").is_err());
    assert_eq!(
        translate_at(0, MODEL, &"x".repeat(10_001), "ru").unwrap_err(),
        TOO_LONG
    );
}

#[test]
fn requires_cloud_disabled_and_rejects_redirect() {
    for response in [json!({}), json!({"cloud":{"disabled":false}})] {
        assert_eq!(run(vec![response], "ru").unwrap_err(), LOCAL_ONLY);
    }
    assert!(run(vec![Value::Null], "ru").unwrap_err().contains("307"));
}

#[test]
fn refuses_missing_remote_and_noncompletion_models() {
    for (stage, patch) in [
        (1, json!({"models":[]})),
        (
            1,
            json!({"models":[{"name":MODEL,"model":MODEL,"remote_model":"other","size":1}]}),
        ),
        (
            2,
            json!({"remote_host":"remote","model_info":{},"capabilities":["completion"]}),
        ),
        (2, json!({"model_info":{},"capabilities":["embedding"]})),
    ] {
        let mut steps = fixtures();
        steps.truncate(stage + 1);
        steps[stage] = patch;
        assert_eq!(run(steps, "ru").unwrap_err(), BAD_MODEL);
    }
}

#[test]
fn rejects_partial_generation_and_never_echoes_errors() {
    let mut steps = fixtures();
    steps[3]["done_reason"] = json!("length");
    assert_eq!(run(steps, "ru").unwrap_err(), TOO_LONG);
    let mut steps = fixtures();
    steps[3]["error"] = json!(SAMPLE);
    assert_eq!(run(steps, "ru").unwrap_err(), INVALID);
}

#[test]
fn local_styles_are_explicit_and_require_cloud_disabled() {
    let generate = |responses| {
        serve(responses, "en", true, |port| {
            styles_at(port, "example", SAMPLE, "en")
        })
    };
    assert_eq!(
        generate(vec![json!({"cloud":{"disabled":false}})]).unwrap_err(),
        LOCAL_ONLY
    );
    let mut steps = fixtures();
    let styles = json!({"answer":"FIFO preserves insertion order.","senior":"Parallel consumers may finish out of order despite FIFO delivery.","example":"Suppose two jobs start in order but the second finishes first."});
    steps[3]["response"] = json!(styles.to_string());
    assert_eq!(generate(steps.clone()).unwrap(), styles);
    steps[3]["response"] = json!(r#"{"answer":"A","senior":"A","example":"B"}"#);
    assert_eq!(generate(steps).unwrap_err(), INVALID);
}
