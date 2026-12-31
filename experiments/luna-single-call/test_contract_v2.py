import json
import unittest

import contract
import contract_v2 as v2
from test_contract import ABSTAIN, CARD, CARDS, CLAIM, DRAFT, body, envelope, wire


class Proposal(unittest.TestCase):
    def test_request(self):
        original = contract.build("Why?", CARDS)
        proposed = v2.build("Why?", CARDS)
        for key in original.keys() - {"instructions", "text"}:
            self.assertEqual(proposed[key], original[key])
        self.assertNotIn("choice to 0", proposed["instructions"])
        self.assertNotIn("empty claims", proposed["instructions"])
        fmt = proposed["text"]["format"]
        self.assertIs(fmt["strict"], True)
        root = fmt["schema"]
        self.assertEqual(root["required"], ["result"])
        branches = root["properties"]["result"]["anyOf"]
        self.assertEqual(len(branches), 3)
        for obj in [root] + branches:
            self.assertEqual(obj["type"], "object")
            self.assertIs(obj["additionalProperties"], False)
            self.assertEqual(set(obj["required"]), set(obj["properties"]))
        for branch, kind, fields in zip(branches, ("card", "draft", "abstain"),
                                        ({"choice"}, {"claims"}, set())):
            props = branch["properties"]
            self.assertEqual(props["kind"], {"type": "string", "enum": [kind]})
            self.assertEqual(set(props), fields | {"kind"})
        self.assertEqual(branches[0]["properties"]["choice"]["enum"], list(range(1, 11)))
        claims = branches[1]["properties"]["claims"]
        self.assertEqual((claims["minItems"], claims["maxItems"]), (1, 4))
        self.assertEqual(original, contract.build("Why?", CARDS))

    def test_normalization(self):
        for result, expected in [
            ({"kind": "card", "choice": 1}, CARD),
            ({"kind": "draft", "claims": [CLAIM]}, DRAFT),
            ({"kind": "abstain"}, ABSTAIN),
        ]:
            self.assertEqual(v2.parse(body({"result": result})), expected)

    def test_invalid_branches(self):
        for result in [
            dict(DRAFT, choice=2), DRAFT, CARD, ABSTAIN,
            {"kind": "draft", "claims": []}, {"kind": "draft"},
            {"kind": "card"}, {"kind": "card", "choice": True},
            {"kind": "card", "choice": 0}, {"kind": "card", "choice": 11},
            {"kind": "abstain", "note": "extra"}, {"kind": "other"}, None,
        ]:
            with self.subTest(result=result):
                self.assertRaises(ValueError, v2.parse, body({"result": result}))

    def test_claim_validation(self):
        for claims in ([CLAIM] * 5, [dict(CLAIM, extra=True)], [{"sentence": "I ran."}],
                       [dict(CLAIM, sentence=" ")], [dict(CLAIM, sources=[])],
                       [dict(CLAIM, sources=[1, 1])], [dict(CLAIM, sources=[True])],
                       [dict(CLAIM, sources=[11])]):
            self.assertRaises(ValueError, v2.parse, body({
                "result": {"kind": "draft", "claims": claims}}))

    def test_wrapper_and_transport(self):
        valid = {"result": {"kind": "abstain"}}
        refused = envelope(json.dumps(valid))
        refused["output"][-1]["content"] = [{"type": "refusal", "refusal": "No"}]
        for raw in (body(DRAFT), body({}), body(dict(valid, extra=0)), wire(refused),
                    wire(envelope('{"result":null,"result":{"kind":"abstain"}}')),
                    b'{"status":"failed",' + body(valid)[1:], b"\xff", None):
            self.assertRaises(ValueError, v2.parse, raw)
