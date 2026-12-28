# The lead's edits between the passes

*The MOR lead's. Each pass of the structural redraft lists its own edits (`pass-N-edits.md`) and guards them; where the lead changes the text itself, when merging a pass, the change is listed here, so that the final compare of pass S5 against sha256 2a6d3bd5… can account for every difference. Each entry: the date, the pass merged, the old text, the new text, the reason. The pass's own guard holds on the pass's head commit, not on the merged tree after an edit listed here.*

## 28 December, merging S2 (pull request 743, head 1d583dad)

- **Old** (the end of the frame's §2 paragraph "**Client conformance.**", his): "…Such a rule holds only in a client that is not compromised; the bytes cannot tell. A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there."
- **New**: his paragraph ends at "the bytes cannot tell."; the sentence stands as its own paragraph after it: "**Stated cost.** A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there."
- **Reason**: the brief of S2 (the lead's) placed the definition "after the sentence that defines *client conformance*", which is inside his paragraph; the session did as told. His paragraphs are not added to; the definition stands beside his, as *included commentary*'s stands in §1. Result sha256 abb30be2…, 1,787 lines.

## 28 December, merging S4 (pull request 752, head c6198199)

- **Old** (the preface's primer, the line for Anchoring): "- Anchoring: an act pointing to a record outside MOR, to state that the act existed at that point in time (§3)."
- **New**: "- Anchoring: the entry of an act, by its act id, in a record outside MOR, which shows that the act existed by that point of the record (§3)."
- **Reason**: the primer repeats the definition's words; S4 changed the definition on his word (the ledger, 28 December) and the brief had not listed the primer's line, which the session reported. Result sha256 below in the merge's pull request.
