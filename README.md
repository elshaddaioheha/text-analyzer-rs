# Text Analyzer

A high-speed command-line text analyzer designed for analyzing sermons, lectures, and study notes. This Rust-based tool provides comprehensive text analysis including word counts, scripture reference detection, and key theme identification.

## Features

- **Basic Statistics**: Word count and character count
- **Scripture Reference Detection**: Automatically finds and lists Bible references in the text (e.g., "John 3:16", "1 John 3:16-18")
- **Key Theme Analysis**: Identifies the top 5 most frequently used words (excluding common stop words)

## Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)

### Build from Source

```bash
# Clone the repository
git clone https://github.com/elshaddaioheha/text-analyzer-rs.git
cd text-analyzer-rs

# Build the project
cargo build --release

# The executable will be in target/release/text_analyzer (or text_analyzer.exe on Windows)
```

## Usage

```bash
# Analyze a text file
cargo run -- <path-to-file>

# Or use the compiled binary
./target/release/text_analyzer <path-to-file>
```

### Example

```bash
cargo run -- sermon.txt
```

**Output:**
```
Analyzing file: "sermon.txt"...

--- Basic Statistics ---
  Word Count: 1250
  Character Count: 6789
------------------------

--- Scripture References Found (3) ---
  1. John 3:16
  2. 1 John 3:16-18
  3. Genesis 1:1
--------------------------------------

--- Top 5 Key Themes (Word Frequency) ---
  - "love" (45 times)
  - "god" (38 times)
  - "faith" (32 times)
  - "christ" (28 times)
  - "hope" (25 times)
-----------------------------------------

Analysis complete.
```

## Project Structure

```
text-analyzer/
├── Cargo.toml          # Project configuration and dependencies
├── README.md           # This file
├── .gitignore          # Git ignore rules
└── src/
    └── main.rs         # Main application code
```

## Development

### Running Tests

```bash
cargo test
```

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

## Dependencies

- **clap**: Command-line argument parsing
- **regex**: Regular expression support for scripture reference detection

## License

This project is licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Author

Oheha - [GitHub](https://github.com/elshaddaioheha)

