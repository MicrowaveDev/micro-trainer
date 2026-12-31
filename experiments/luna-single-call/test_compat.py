import json
import unittest

import compat
import contract
import contract_v2
from test_contract import ABSTAIN, CARD, CLAIM, DRAFT, body, envelope, wire


def shapes(result):
    return result, {"result": result}


class Compatibility(unittest.TestCase):
    def test_strict_and_default_variants(self):
        for expected, minimal in (
            (CARD, {"kind": "card", "choice": 1}),
            (DRAFT, {"kind": "draft", "claims": [CLAIM]}),
            (ABSTAIN, {"kind": "abstain"}),
        ):
            flat = body(expected)
            nested = body({"result": minimal})
            self.assertEqual(compat.parse(flat), (contract.parse(flat), "strict_v1"))
            self.assertEqual(compat.parse(nested), (contract_v2.parse(nested), "strict_v2"))
            self.assertEqual(compat.parse(body(minimal)), (expected, "flat_omissions"))
            self.assertEqual(compat.parse(body({"result": expected})), (expected, "nested_defaults"))
        for partial in (dict(kind="abstain", choice=0), dict(kind="abstain", claims=[])):
            self.assertEqual(compat.parse(body(partial)), (ABSTAIN, "flat_omissions"))
            self.assertEqual(compat.parse(body({"result": partial})), (ABSTAIN, "nested_defaults"))

    def test_mixed_draft_discards_text_only_after_unanimous_evidence(self):
        for choice in range(1, 11):
            claim = dict(CLAIM, sources=[choice])
            for count in range(1, 5):
                for payload in shapes(dict(DRAFT, choice=choice, claims=[claim] * count)):
                    raw = body(payload)
                    self.assertRaises(ValueError, contract.parse, raw)
                    self.assertRaises(ValueError, contract_v2.parse, raw)
                    self.assertEqual(compat.parse(raw),
                                     (dict(CARD, choice=choice), "mixed_draft_to_card"))

    def reject(self, result):
        for payload in shapes(result):
            with self.subTest(payload=payload):
                self.assertRaises(ValueError, compat.parse, body(payload))

    def test_later_claim_and_citation_checks(self):
        first = dict(CLAIM, sources=[1])
        invalid = [None, {}, dict(first, extra=0), dict(first, sentence=" \n"),
                   dict(first, sentence="\ud800"), dict(first, sentence=1),
                   {"sentence": "I chose blue."}, {"sources": [1]}]
        invalid.extend(dict(first, sources=ids) for ids in (
            None, 1, [], [1, 1], [True], [False], [1.0], ["1"], [0], [11], [{}], [[]]))
        for choice in (0, 1):
            for bad in invalid:
                self.reject(dict(DRAFT, choice=choice, claims=[first, bad]))
            for claims in ([], None, {}, [first] * 5):
                self.reject(dict(DRAFT, choice=choice, claims=claims))
        for ids in ([2], [1, 2], [2, 1], list(range(1, 11))):
            claims = [first] * 3 + [dict(first, sources=ids)]
            self.reject(dict(DRAFT, choice=1, claims=claims))
            draft = dict(DRAFT, claims=claims)
            self.assertEqual(compat.parse(body(draft))[0], draft)

    def test_invalid_outcomes_and_hidden_fields(self):
        for choice in (True, False, None, "1", 1.0, 0.0, -1, 11, [], {}):
            for result in (CARD, ABSTAIN, dict(DRAFT, claims=[dict(CLAIM, sources=[1])])):
                self.reject(dict(result, choice=choice))
        for result in (None, [], {}, {"choice": 1}, {"kind": "card"}, {"kind": "draft"},
                       dict(CARD, choice=0), dict(CARD, claims=[dict(CLAIM, sources=[1])]),
                       dict(ABSTAIN, choice=1), dict(ABSTAIN, claims=[CLAIM]),
                       dict(ABSTAIN, claims=None), dict(ABSTAIN, kind=[]),
                       dict(CARD, extra=None), dict(DRAFT, choice=1, note="hidden"),
                       dict(ABSTAIN, result=CARD), {"result": CARD, "choice": 1}):
            self.reject(result)
        self.assertRaises(ValueError, compat.parse, body({"result": {"result": CARD}}))

    def test_invalid_output_is_distinct_from_envelope_error(self):
        for text in ('{"kind":"abstain","kind":"abstain"}',
                     '{"result":null,"result":{"kind":"abstain"}}',
                     json.dumps(DRAFT).replace('"sources"', '"sources":[], "sources"'),
                     'Answer: {"kind":"abstain"}', json.dumps(CARD) + "{}", "NaN"):
            with self.assertRaises(ValueError) as caught:
                compat.parse(wire(envelope(text)))
            self.assertNotIsInstance(caught.exception, compat.ResponseError)

    def test_provider_failures_even_with_abstention(self):
        response = envelope('{"result":{"kind":"abstain"}}')
        reasoning, message = response["output"]
        part = message["content"][0]
        refusal = {"type": "refusal", "refusal": "Declined"}
        for raw in (None, "{}", b"\xff", b'{"error":{"code":"server_error"}}',
                    b'{"status":"failed",' + wire(response)[1:], wire(response) + b"{}"):
            self.assertRaises(compat.ResponseError, compat.parse, raw)
        for change in (dict(status="failed"), dict(status="incomplete"), dict(error={}),
                       dict(incomplete_details={}), dict(object="error"), dict(output=[]),
                       dict(output=[message, message]), dict(output=[reasoning]),
                       dict(output=[dict(reasoning, error={}), message]),
                       dict(output=[{"type": "function_call"}, message])):
            self.assertRaises(compat.ResponseError, compat.parse, wire(dict(response, **change)))
        for change in (dict(role="user"), dict(status="failed"), dict(error={}),
                       dict(content=[refusal]), dict(content=[part, refusal]),
                       dict(content=[part, part]), dict(content=[dict(part, error={})]),
                       dict(content=[dict(part, refusal="Declined")])):
            bad = dict(response, output=[dict(message, **change)])
            self.assertRaises(compat.ResponseError, compat.parse, wire(bad))
