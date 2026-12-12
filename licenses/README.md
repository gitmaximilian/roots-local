# Third-party components

Roots Local is Apache-2.0. The Typst compiler, compiled into the PDF WebAssembly module, is distributed under Apache-2.0 with a separate upstream notice. See [LICENSE](typst-LICENSE) and [NOTICE](typst-NOTICE). The fonts in `fonts/` are copied unchanged from their upstream releases: Figtree, used by the app and the reports, under the SIL Open Font License 1.1 (see [Figtree-OFL.txt](Figtree-OFL.txt)), and DejaVu Sans Mono under the Bitstream Vera and DejaVu licenses from `typst-assets` 0.15.1 (see [typst-assets-NOTICE](typst-assets-NOTICE)).

The frontend uses React, Lucide, PDF.js and qrcode-generator (MIT, Kazuhiko Arase) for the QR code of the medicine pass. The dot map of the ancestry estimate is derived from Natural Earth 1:110m land, which is in the public domain. See their upstream package licenses and the locked versions in the repository. Rust dependencies and their exact versions are listed in Cargo.lock.

The starter catalog contains original summaries and reference variant identifiers and coordinates checked against dbSNP. Scientific papers are linked and are not redistributed. Imported third-party catalogs, PGS weights and reference FASTA files retain their own terms. Their license and origin should travel with the catalog package.
