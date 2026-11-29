# stand-in: the ordered record's act, waits for Development and Identity

*For "Keeper service: the ordered record", draft 1. Draft 26 has no keeper's record (encoding 3, item 23: "a keeper keeps no record in draft 26, 5.8.1"). A record is a service's act, of a cMIP's own act type (header draft 1, C3: "where `spec` names a cMIP's act type, that cMIP and the type's number"), signed by the service's identity. Development gives a cMIP's act types; Identity the service's identity. Neither is written for this. Swapped when they are; never folded into the text.*

The stand-in's form, in the vectors:

- `record`: an id (`rec:...`), its `signer` (the service's test identity, the same name as its keeper identifier, `keeper:test-s`), and `order`: a list of act ids, first received first. Its position in the list is the act's position.

**stand-in: declaration form, waits for Development.** A K3 cMIP that reads the record declares, in plain words, that it needs a keeper: the service named by its parameter `ordered_record_service`, among the Terms' keepers.

**Open (INFERRED, friction F13):** the record's act has no route to a text in header draft 1's routes table, which lists the acts of Envelopes, Money, Agreements and Development, not a cMIP's own act type.
