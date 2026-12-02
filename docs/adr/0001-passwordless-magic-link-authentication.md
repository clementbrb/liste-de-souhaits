# Passwordless magic-link authentication

Members sign in with a signed, 30-minute link sent to their e-mail address; the application stores no usable password at all (the `password` column exists only because the framework's session guard requires one, and is filled with a random value).

**Considered options**: e-mail + password accounts, or magic links. Chosen: magic links, because this is a small closed family circle where every member already has an e-mail address, and password management (reset flows, hashing policy, lockout) would be dead weight. The trade-off is a dependency on e-mail deliverability and a slightly weaker link security model, mitigated by the short expiry and single-use signed URL.
