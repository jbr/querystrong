# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.1](https://github.com/jbr/querystrong/compare/v0.4.0...v0.4.1) - 2026-12-29

### Security

- A key with enough nested brackets, such as `a[b][b][b]…=c`, overflowed the stack, which aborted
  the whole process. In a release build, a 3.5 KB key was enough on a thread with a 2 MiB stack. By
  default, a key can now have at most 32 segments, counting the one before the first bracket:
  `a[b][c]` has three. `QueryStrong::parse` skips a longer key, reports it in `QueryStrong::errors`,
  and still parses the rest of the query. `append` returns an error for one. Every earlier version
  is affected.
- A query that conflicted with the same value many times, such as `a[b]=1&a=2&a=2&a=2…`, used memory
  in proportion to the square of its length, because every error held a copy of the existing value.
  Parsing a 16 KiB query could take 270 MB. `Error::CouldNotAppend` now has an empty map in place of
  an existing map, and cuts an existing string short after 64 bytes. Only 0.4.0 is affected.
- Parsing a list with numeric indices, such as `a[0]=x&a[1]=y&a[2]=z…`, took time in proportion to
  the square of its length. A 32 KiB query could take 0.2 seconds. It now takes about a millisecond.
  Only 0.4.0 is affected.

### Added

- `QueryStrong::parse_with_options` takes an `Options`, which can change the limit on segments with
  `Options::with_max_segments`.

## [0.4.0](https://github.com/jbr/querystrong/compare/v0.3.0...v0.4.0) - 2026-02-26

### Other

- improve root docs and README
- Improvements ([#8](https://github.com/jbr/querystrong/pull/8))
- Bump peaceiris/actions-gh-pages from 3.9.2 to 3.9.3 ([#6](https://github.com/jbr/querystrong/pull/6))
