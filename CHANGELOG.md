# Changelog
All notable changes to this project are documented in this file.

## [3.2] - Unreleased
- Introduced Slint UI tests using the `uiprobe` crate

## [3.1] - 2026-11-22
- Adding support for configuring MAME "Artwork" and "BGFX" paths and MAME video options (`-video` at the command line)
- Created a "recently loaded images" feature that tracks up to ten images for quick access (without going through a file dialog)
- The "Joysticks and Controllers" dialog can now set inputs on a device (player in MAME terms) basis
- Image loading now supports Zip and 7z archives, including multi file archives
- Snapshot loading will now recognize parent snapshots in absence of clone-specific snapshots, and loading is now asynchronous
- Double clicking on an item will now run it
- Removing support for RAM sizes (which was merged into general device configurations in MAME 0.290)
- Now only showing the tape control if a cassette image is actually loaded
- The "Reset MAME" menu option is enabled when an emulation is running (with a warning)
- Searching will ignore leading and trailing whitespace for the target text
- Simplifications to `worker_ui` LUA plugin (removing support for older MAMEs, moving startup orchestration to core application)
- Now using an off the shelf version of Slint (1.19); no more hacked builds
- Various cosmetic improvements

## [3.0] - 2026-09-04
- After three years, this is a complete rewrite of BletchMAME in Rust using the Slint toolkit
- Instead of launching MAME for each emulation session, MAME is now spun up and reused across emulation sessions
- Very fast system and software list lookup
- Dark mode support
- Too many other user interface changes to list; this is a completely new application
- Special thanks to "nerd4gw" for collaborating with this complete reinvention of BletchMAME

## [2.17] - 2023-07-13
- Maintenance release

## [2.16] - 2022-08-14
- History.xml and 7-Zip support

## [2.15] - 2022-05-22
- Miscellaneous UI enhancements

## [2.14] - 2022-03-26
- Cassette device UI and miscellaneous enhancements

## [2.13] - 2022-02-26
- Maintenance update

## [2.12] - 2022-02-17
- MAME.ini importing

## [2.11] - 2021-12-27
- Maintenance update

## [2.10] - 2021-12-05
- Improved auditing and miscellaneous enhancements

## [2.9] - 2021-10-23
- Experimental auditing support

## [2.8] - 2021-08-29
- Maintenance update

## [2.7] - 2021-08-27
- Maintenance update

## [2.6] - 2021-03-06
- Many more folders

## [2.5] - 2021-01-31
- Initial Folder and Snapshot View

## [2.4] - 2021-01-03
- Slot support

## [2.3] - 2020-12-13
- Bug fixes

## [2.2] - 2020-10-03
- Cheat support

## [2.1] - 2020-08-29
- Bug fixes

## [2.0] - 2020-08-23
- Overhaul of BletchMAME application
- Transitioned from wxWidgets to Qt

## [1.9] - 2020-05-20
- Support for movie recordings

## [1.8] - 2020-02-16
- Debugger support

## [1.7] - 2019-12-28
- Minor usability improvements

## [1.6] - 2019-11-24
- Bug fixes

## [1.5] - 2019-11-10
- Support for MAMEUI-style icon packs

## [1.4] - 2019-11-03
- Full software list support

## [1.3] - 2019-10-09
- Basic software list support

## [1.2] - 2019-09-18
- Bug fixes

## [1.1] - 2019-09-08
- Bug fixes

## [1.0] - 2019-09-07
- Initial release
- Written in C++ with the wxWidgets toolkit
