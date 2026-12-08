# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/)
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.12] - 2026-12-08

### Chores

- cargo update

### Features

- add second_word and refresh locked dependencies (#131)

## [0.1.11] - 2026-12-04

### Chores

- cargo update
- sync the managed files with the released templates (#121)
- sync the managed files with the released templates (#122)

### Documentation

- document first_word in the README and API page (#120)

### Features

- add nth_word to return the nth word of a text (#126)

## [0.1.10] - 2026-11-28

### Chores

- cargo update
- sync the managed files with the released templates (#112)
- sync the managed files with the released templates (#113)

### Features

- add first_word and roll back itoa in the lockfile (#114)

## [0.1.9] - 2026-11-24

### CI

- read the automation App secrets from the automation environment (#96)

### Chores

- cargo update
- sync the managed files with the released templates (#95)
- sync the managed files with the released templates (#100)

### Features

- the daily agent audit (#99)
- add last_word, and roll memchr back in Cargo.lock (#101)

## [0.1.8] - 2026-11-23

### CI

- pass the App secrets to the shared docs workflows (#88)

### Chores

- cargo update

### Features

- add word_lengths, and roll itoa back in Cargo.lock (#90)

## [0.1.7] - 2026-11-23

### Chores

- cargo update

### Features

- add unique_word_count, and roll memchr back in Cargo.lock (#83)

## [0.1.6] - 2026-11-22

### CI

- stop granting actions: read to the security job (#59)

### Chores

- cargo update

### Features

- add shortest_word, and roll unicode-ident back in Cargo.lock (#60)

## [0.1.5] - 2026-11-22

### Features

- add is_palindrome, and roll itoa back in Cargo.lock (#66)

## [0.1.4] - 2026-11-19

### Build

- drop the rust-version floor so the fixture tracks the supported window (#55)

### Chores

- cargo update

## [0.1.3] - 2026-11-19

### CI

- pass the automation App secrets to the release (#44)

### Chores

- cargo update

### Features

- add title_case, and roll memchr back in Cargo.lock (#49)

## [0.1.2] - 2026-11-18

### Chores

- cargo update

### Documentation

- describe the Rust gate as lines and regions, with the release build (#31)

### Features

- add letter_count, and roll itoa back in Cargo.lock (#35)

## [0.1.1] - 2026-11-17

### Build

- raise the rust-version floor to 1.98 (#17)

### CI

- move the nightly ops cron to the 01:xx UTC hour (#16)

### Chores

- sync the managed files with the released templates (#14)
- sync the managed files with the released templates (#26)

### Documentation

- list the doctests, the formatting check and the README step for a new function (#19)

### Features

- add longest_word, and roll memchr back in Cargo.lock (#25)

## [0.1.0] - 2026-11-14

### CI

- run CodeQL on Rust so PRs can merge (#4)

### Chores

- step 3 - vergil.toml
- step 4 - config files
- step 6 - CI/CD workflows
- step 7 - docs site

### Features

- add reverse_words, which reverses a text's word order (#8)
