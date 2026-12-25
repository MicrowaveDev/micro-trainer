# Replay v1

The 52 cards are fictional. Index pairs by (documentKey, blockKey). The 30 isolated turns use unique block keys for scoring. Cases 1–8 are exact, 9–16 paraphrases, 17–20 follow-up, hesitation, spelling and interruption, 21–25 abstentions and 26–30 negative triggers. Case 17 deliberately conflicts with the selected tag. Boundaries are scripted speech slots, not measured phoneme times. Use mono signed PCM16 at 16000 Hz per channel and count milliseconds from a common monotonic start. A replay tone marks activity only. Injecting the reference text tests downstream behaviour separately from ASR.

Report OS, model, input mode, sessionId, sequence, elapsedMs, channel, turnId, revision, segment end, recognition, search and paint times where measured. Count top one, top three, false answers, duplicate or unwanted calls and misses separately. Include CPU, peak RSS and archive bytes. Leave unobserved metrics explicitly unavailable.
