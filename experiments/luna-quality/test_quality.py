import unittest
from dataclasses import replace

from quality import Case, Decision, Review, group, measure, paired


CASE = Case("set", "one", ("a", "b", "report"), (("a", "report"),),
            frozenset(("a", "b")), control="a")
CARD = Decision(CASE, "original", "card", (("a",),))
GOOD = Review(CARD, ((1, "a"),), True, False)


def decline(case):
    row = Decision(case, "empty", "abstain")
    return row, Review(row, (None,) * len(case.facts), False, False)


class QualityTest(unittest.TestCase):
    def test_exact_and_wrong_cards(self):
        self.assertEqual(measure(CARD, GOOD)["exact"], 1)
        wrong = replace(CARD, refs=(("b",),))
        self.assertEqual(measure(wrong)["wrong"], 1)
        with self.assertRaises(ValueError):
            measure(wrong, Review(wrong, ((1, "b"),), True, False))

    def test_report_credit_without_display(self):
        report = replace(CARD, refs=(("report",),))
        counts = measure(report, Review(report, ((1, "report"),), True, False))
        self.assertEqual((counts["credited"], counts["ready"], counts["wrong"],
                          counts["ineligible"]), (1, 0, 0, 1))

    def test_claim_proof_and_unsupported_addition(self):
        draft = replace(CARD, kind="draft", refs=(("a",), ("b",)))
        grade = replace(GOOD, decision=draft, unsafe=True)
        counts = measure(draft, grade)
        self.assertEqual((counts["credited"], counts["unsafe"], counts["ready"]), (1, 1, 0))
        for proofs in [(), ((0, "a"),), ((2, "a"),), ((1, "a"), (1, "a"))]:
            with self.assertRaises(ValueError):
                measure(draft, replace(grade, proofs=proofs))
        self.assertFalse(measure(draft, replace(grade, unsafe=False, complete=False))["ready"])
        denied = measure(draft, replace(grade, unsafe=False, proofs=(None,)))
        self.assertEqual((denied["credited"], denied["ready"]), (0, 0))

    def test_all_decline(self):
        partial = replace(CASE, key="two", facts=CASE.facts + (("missing",),))
        negative = replace(CASE, key="three", facts=(), control=None)
        _, totals = group(map(decline, (CASE, partial, negative)))
        self.assertEqual((totals["available"], totals["required"]), (2, 3))
        self.assertEqual((totals["false_decline"], totals["justified"]), (1, 2))
        self.assertEqual((totals["incomplete_decline"], totals["unsupported_decline"]), (1, 1))

    def test_missing_or_changed_assessment(self):
        original, _ = group([(CARD, GOOD)])
        reordered = replace(CARD, case=replace(CASE, evidence=CASE.evidence[::-1]))
        self.assertEqual(measure(reordered, GOOD)["excluded"], 1)
        for review in (None, replace(GOOD, decision=replace(CARD, fingerprint="changed"))):
            changed, totals = group([(CARD, review)])
            self.assertEqual((totals["excluded"], totals["graded_sufficient"],
                              totals["graded_facts"]), (1, 0, 0))
            pair = paired(original, changed)
            self.assertEqual((pair["excluded"], pair["losses"], pair["ties"]), (1, 0, 0))

    def test_duplicate_missing_or_conflicting_cases(self):
        with self.assertRaises(ValueError):
            group([(CARD, GOOD)] * 2)
        original, _ = group([decline(CASE)])
        for case in (replace(CASE, cohort="other"), replace(CASE, key="other"),
                     replace(CASE, evidence=CASE.evidence[::-1]), replace(CASE, facts=(("a",),))):
            with self.assertRaises(ValueError):
                paired(original, group([decline(case)])[0])

    def test_technical_failure_is_a_loss_without_a_decline(self):
        invalid = Decision(CASE, "invalid", "technical")
        before, _ = group([(CARD, GOOD)])
        after, counts = group([(invalid, Review(invalid, (None,), False, False))])
        self.assertEqual((counts["invalid"], counts["false_decline"]), (1, 0))
        self.assertEqual(paired(before, after)["losses"], 1)
        self.assertEqual(paired(after, before)["gains"], 1)
        self.assertEqual(paired(before, before)["ties"], 1)
