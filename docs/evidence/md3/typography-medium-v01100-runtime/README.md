# q100 runtime evidence packet

This packet tool seals evidence only after the original q100 Browser and
headless Native runs pass their own readers. It does not launch either run.

The source is `7376bcf2ba3ca8b95f2697d1e156de41191dadc8`, tree
`05cf479c301c2943817bfb1125cdd1f21af7d478`, parent
`39149874144ba4a739e14a611232ce99156addde`, with 737 tracked files and
manifest SHA-256
`0b6ce1ecc8058709e5104c176797406266c5cb9e63d299010ff6c7d03b6a92d6`.
The required stock manifest SHA-256 is
`ec983629022e85071039dee2899690f8d0281a99a651e1de1aa2c110ce2cee73`.

The packet includes the full two-profile, two-repeat native evidence folder,
original Browser run log and window receipt, the complete 420-step Browser
summary, original typography and Tabs divider images, source and build seals,
and the independent offline readers. The Browser runner must report 420
steps, at least 420 checks, passing headless/window guards, and passing
independent three-weight PNG readback. The Native runner must verify both
profiles, both repeats, Page.screenshot/CLI/MCP parity, semantic receipts,
foreground counts, and zero visible windows.

No package is created until both original run folders exist and pass. The
result is a locally sealed packet for later archive review. It does not prove
GitHub archival or release publication.
