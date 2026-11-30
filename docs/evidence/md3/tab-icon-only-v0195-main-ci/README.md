# Surface v0.1.95 Icon-only Tabs main CI

[Original main attempt](https://github.com/faberline/surface/actions/runs/46413476257) tested 6e42f8829054d94091b6804b8d8ec6e759fadb3b.
The checkout incorporates one intervening docs-only commit. The source provenance records the only changed blob.
The first attempt ran 413 ordered Material steps and 20 IME cases. The verifier checks the original icon-only artwork pixels and keyboard reveal, plus inherited badge, tab color and Hero controls evidence.

Run python3 -B original-main/acquire.py verify original-main --seal 9c5a203372a2edbe9982fc8052d9362b85ffcc91b7bddd97c1c2f1b5864c3b67 from this directory. The verifier requires Pillow.
