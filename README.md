# semcmp

Compare semantic versions from the shell. Prints the greater version, or `equal` when precedence matches. Build metadata is ignored; prerelease identifiers follow SemVer 2.0.0 precedence.

```sh
cargo run --quiet -- 1.2.3 1.10.0
```

```text
1.10.0
```

## Quick start

```sh
cargo build --release
./target/release/semcmp 1.2.3 1.10.0
```

Exit code 0 on successful comparison, 2 on usage or parse errors.

## How it works

- Split each argument into major, minor, patch, and optional prerelease.
- Compare numeric core fields first.
- A version without a prerelease outranks one with a prerelease.
- Numeric prerelease identifiers compare numerically; alphanumeric identifiers compare lexicographically.
- Shorter prerelease lists lose when all shared identifiers match.
- Build metadata after `+` is ignored for precedence.

## Examples

```sh
semcmp 1.0.0-alpha 1.0.0-beta
semcmp 1.0.0-alpha.2 1.0.0-alpha.10
semcmp 2.0.0 2.0.0+build.7
```

```text
1.0.0-beta
1.0.0-alpha.10
equal
```

## Output format

The program prints exactly one line: the greater version, or `equal` when both versions have identical precedence. Parse failures print a diagnostic to stderr and exit 2.

## Edge cases

| Input | Result |
| --- | --- |
| `1.0.0` vs `1.0.0-rc.1` | `1.0.0` |
| `1.0.0-alpha` vs `1.0.0-alpha.1` | `1.0.0-alpha.1` |
| `1.0.0+001` vs `1.0.0+002` | `equal` |
| `01.2.3` vs `1.2.3` | parse error |

## Tests

```sh
cargo test
```

The unit tests live beside the comparator in `src/semver.rs`; integration tests exercise the binary in `tests/cli.rs`.

## Limits

Only SemVer 2.0.0 strings are accepted. Leading zeroes in numeric core or numeric prerelease fields are rejected. Build metadata is validated but not ordered.
