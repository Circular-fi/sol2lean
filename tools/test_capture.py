#!/usr/bin/env python3
"""The message rebuilt from a captured record is the one on the wire, in each transaction version
(`python3 -I tools/test_capture.py`; test_capture.jsonl: three mainnet transactions)."""
import json, os, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import capture  # noqa: E402
import circular  # noqa: E402

with open(os.path.join(HERE, "test_capture.jsonl")) as f:
    RECORDS = [json.loads(line) for line in f]


class Versions(unittest.TestCase):
    def test_versions(self):
        """Legacy, version 1 with every budget field, version 1 with two of them."""
        self.assertEqual([(r["version"], len([v for v in (r["transactionConfig"] or {}).values() if v is not None]))
                          for r in RECORDS], [(1, 4), ("legacy", 0), (1, 2)])

    def test_message(self):
        for r in RECORDS:
            sigs, msg, keys, signers = circular.wire(r["wire"])
            with self.subTest(r["signature"][:8]):
                self.assertEqual([circular.b58enc(s) for s in sigs], r["signatures"])
                self.assertEqual([circular.b58enc(k) for k in keys], r["accountKeys"])
                self.assertEqual(signers, r["header"]["numRequiredSignatures"])
                self.assertEqual(capture.message_bytes(r), msg)


if __name__ == "__main__":
    unittest.main()
