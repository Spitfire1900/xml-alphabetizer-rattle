# XML Alphabetizer in Rattle

[XML Alphabetizer](https://www.codeproject.com/Articles/166357/XML-Alphabetizer) by Matt
Heidenreich sorts the elements and attributes of an XML document alphabetically. This is a port
to [Rattle](https://github.com/anthropics/rattle), a Rust-like language whose compiler proves
what it builds. It is ported from [xml-alphabetizer-py](https://github.com/Spitfire1900/xml-alphabetizer-py),
a Python and Tkinter port of the C# fork [jafin/XML-Sorter](https://github.com/jafin/XML-Sorter).
Rattle has no GUI toolkit, so the Tkinter window becomes a command line that does what the
window's **Generate** button does.

| Folder | Contents |
|---|---|
| `alphabetizer/` | A library crate: an XML parser in place of lxml, the sorter, and a writer that indents as lxml does. Its tests are in `src/tests.rs`. |
| `cli/` | The `xml_alphabetizer` executable |
| `tests/compare_with_python.py` | Sorts generated documents with both versions and compares them byte for byte |
| `tests/reference_sorter.py` | The Python port's sorter, which the comparison checks against |

Both crates are `.rs` files, so they are in Rattle's
[Rust dialect](https://github.com/anthropics/rattle/blob/main/rattle/tests/dialect/README.md):
the build proves them free of undefined behaviour, with no contracts or proofs by hand.
That is all the verdict claims. The program may still panic (an abort in Rattle) or print
the wrong answer, and the tests and the comparison with Python check the answers.

## Download

Each [release](https://github.com/Spitfire1900/xml-alphabetizer-rattle/releases) has
`xml-alphabetizer-x86_64-linux`, a proved static executable for x86-64 Linux that needs no
libc, and its `SHA256SUMS`.

## Build

Rattle has no releases, so its compiler has to be bootstrapped from source. That takes a few
hours, 16 to 32 GiB of memory and about 10 GB of disk, x86-64 Linux with AVX2, and Docker.

    ./docker.sh image       # the toolchain image: Debian, rustup, Bazelisk
    ./docker.sh bootstrap   # clones Rattle into the volume rattle-src and builds its compiler
    ./docker.sh build       # proves and builds the port, runs its tests

The last step writes `out/xml-alphabetizer`, a static executable. The volume keeps Rattle's
checkout, its compiler and Bazel's cache between runs. `docker-bootstrap.sh` pins the commit of
Rattle. To save hours it stops after the bootstrap's stage 3, a dev build of the full compiler,
and skips the two O3 rebuilds that only check that the compiler reproduces itself. `FULL=1`
runs them too. `RATTLE_MEMORY` sets the container's memory limit (12g); the build itself needs
about 10 GB.

### With a prebuilt compiler

Anthropic publishes no images. An unofficial one, `campcnd14/rattle` on Docker Hub, skips the
bootstrap, and the build then takes about 10 minutes:

    ./docker.sh build-prebuilt

Its Rattle sources match the pinned commit file for file, but it leaves out `rattle/third_party`,
where some of the logic links to, and no proved build works without that folder.
`docker-prebuilt.sh` fetches that folder alone, at the same commit, into the volume
`rattle-prebuilt`. Rattle's compiler also checks the proofs, so this trusts an executable from an
unknown publisher: prefer the bootstrap for anything that matters.

## Run

    out/xml-alphabetizer [--min-depth N] [--sort-attribute NAME] \
        [--attribute-order none|ascending|descending] SOURCE

Like the window, it adds `.xml` to `SOURCE` unless the name as typed is a file, prints the
result, and writes it to `result.xml` in the current folder, replacing any there. A message
that the window would show in a dialog goes to standard error with the dialog's title, and
the exit status is 1, or 2 for a bad option.

## Check

    ./docker.sh build                                       # includes the tests
    python3 tests/compare_with_python.py out/xml-alphabetizer 3000

The comparison needs Python 3 and [lxml](https://lxml.de) (`pip install lxml`, or
`apt install python3-lxml`), as the Python version does.

## Validation

Measured for release v0.1.0:

- **Compiler.** Rattle pinned at commit
  [`3237c1496bb7566637d2bacf51c67d8c984d4e56`](https://github.com/anthropics/rattle/commit/3237c1496bb7566637d2bacf51c67d8c984d4e56),
  bootstrapped from source in Docker through stages 0 to 3 (stage 1 takes about 4 hours on
  8 cores). The resulting compiler, `build/rattle`, has SHA-256
  `3766975e477db29a75ae4b765d91fe4ec3094f4bcc62986fa131cce1e2accda5`.
- **Proofs.** The Bazel build proves `//alphabetizer`, `//cli:xml_alphabetizer` and the test
  harness: each has its theorems and a verdict, with no axioms. The verdict covers memory safety
  (no undefined behaviour) of the Rust-dialect crates, not functional correctness.
- **Tests.** `bazel test //alphabetizer:alphabetizer_test`: 24 passed, 0 failed.
- **Reproducibility.** The executable built by the bootstrapped compiler and the one built by
  the unofficial prebuilt image `campcnd14/rattle` are byte for byte the same, and separate builds
  reproduce it: SHA-256 `2a8c908c56e17011d90f67b955f6c6d105e66773e611aeee96ccd5c0b8dd30ae`.
- **Against Python.** `compare_with_python.py` with 3000 generated documents: 0 differences from
  the Python and lxml version.

The prebuilt image is unofficial. Its sources match the pinned commit file for file, but it leaves
out `rattle/third_party`, which `docker-prebuilt.sh` fetches; prefer the bootstrap.

## Differences from the Python version

The output matches lxml's for the documents that both read, including its escaping, its
`{uri}local` names for sorting, and which namespace declarations it keeps. The parser is
smaller than libxml2:

- It reads UTF-8, US-ASCII and ISO-8859-1. Other encodings, UTF-16 included, are an error.
- It expands entities that the internal subset declares with plain text. An external entity,
  or one whose text has markup, is an error. The rest of the document type is skipped.
- Error messages follow libxml2's wording for common mistakes, but not for every one.
- Ordering folds case as Python's `str.casefold` does for the letters that commonly differ
  from lowercase, such as `ß`, but not for every character Unicode folds.

Like the original, the output has no XML declaration, comments or processing instructions, and
text mixed between child elements is dropped. Keep your source file.

## Licence

[Code Project Open License 1.02](LICENSE.txt), the licence of the original XML Alphabetizer.
