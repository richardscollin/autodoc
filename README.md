# Autodoc

Use mdbook without having to write a configuration file.

## Installation

    cargo install --locked --git https://github.com/richardscollin/autodoc

Note that this project is NOT the same as `autodoc` on crates.io.

## Usage

1. Your project must have a `/doc` directory with markdown files
2. You can use numeric prefixes (`01-`, `02-`, etc.) to control chapter order
3. mdbook output is placed at `target/autodoc/book`
4. html web docs are automatically

```
$ tree
doc/
├── index.md
├── 01-introduction/
│   ├── index.md
│   └── 01-getting-started.md
├── 02-features/
│   └── index.md
└── 03-examples/
    └── index.md

$ autodoc
Book built successfully in: /home/user/project/target/autodoc/book
```
