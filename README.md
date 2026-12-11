# The Theory of Error-Correcting Codes: study guide

An independent companion to the **1977 North-Holland first edition** by Florence Jessie MacWilliams and Neil J. A. Sloane. The [publisher's book preview](https://api.pageplace.de/preview/DT0400.9780080954233_A23544044/preview-9780080954233_A23544044.pdf#page=14) reproduces the print contents in the third printing (1981) of that edition. The [coauthor's bibliography](https://neilsloane.com/doc/ms77.html) distinguishes the edition from its later impressions. Chapter and section numbers follow the print contents; titles and explanations are original or paraphrased. The book is not bundled or licensed here.

- Read [Start here](start.md), then the [chapter index](CHAPTERS.md). For a searchable reader, run `python3 -m http.server 8000` from this directory and open [localhost:8000](http://localhost:8000/). The reader uses pinned CDN scripts; the Markdown, code, and tests run independently of them. GitHub Pages is not enabled by this guide.
- Run the local labs with Python 3.10+ and Rust (edition 2021), without package dependencies.

```sh
python3 -m unittest discover -s tests -v
python3 examples/python/code_duality.py
python3 examples/python/rs_erasures.py
out=$(mktemp -d)
for lab in code_duality rs_erasures; do
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "$out/$lab-test" &&
    "$out/$lab-test" || exit 1
  rustc --edition=2021 "examples/rust/$lab.rs" -o "$out/$lab" &&
    "$out/$lab" || exit 1
done
```

Covered material includes linear and nonlinear codes, finite fields, duality, cyclic/BCH/RS/MDS codes, Reed–Muller variants, code bounds, invariant theory, Golay codes, association schemes, and both appendices. The [license](LICENSE) applies only to the original material in this repository.
