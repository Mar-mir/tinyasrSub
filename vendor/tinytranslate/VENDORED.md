Vendored from https://github.com/dkaraush/tinytranslate
Pinned commit 7a5531ca12c0712394664dd7dc9f94d888c9a6c5

Only the Rust source, Cargo.toml, LICENSE and README.md are vendored.
The upstream repository also contains every language model pack.
A Cargo git dependency therefore downloads hundreds of megabytes.
Vendoring the source keeps CI fast and reproducible.

Two large source files are stored as .partNN chunks in this repository
because of upload size limits. The build workflow reassembles
src/kernels.rs and src/model.rs from their parts before compiling.
Concatenating the parts in name order reproduces the pinned files.

License is Apache License 2.0. See LICENSE in this folder.
Model packs are downloaded separately from the same pinned commit
and verified by size and SHA256 in the build workflow.
