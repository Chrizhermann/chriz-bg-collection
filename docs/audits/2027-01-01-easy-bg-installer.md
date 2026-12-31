# Windows installer checks for Easy BG issues 2 and 3

These isolated checks preceded [Easy BG 0.1.37](../package-acceptance-0.1.37-2027-01-01.md)
and [Easy IWD 0.1.49](../package-acceptance-iwd-0.1.49-2027-01-01.md).
The reporting machine has not been tested.

## [Removing an external installation](https://github.com/Chrizhermann/chriz-easy-bg/issues/2)

The installer accepts a named folder immediately below a drive root. Removal
used to refuse that folder before checking its records. A disconnected drive
also left the normal target lock without a mounted ancestor.

- With the drive connected, the named folder still needs verified ownership,
  a matching confirmation, a lock, and the usual overlap and link checks.
  Drive roots, share roots and protected locations stay excluded.
- With the drive offline, **Remove from list** forgets the matching entry
  under the recorded target lock. It preserves the files and local save
  profile, even if the profile appears unused. Reconnect before confirming
  if the intention is to delete the installation files.

Windows tests cover ordinary and verbatim drive paths, absent drive letters,
both completed and incomplete registrations, lock contention, changed records,
and preservation of the local profile. No physical drive was disconnected.

## [EET core and diagnostics](https://github.com/Chrizhermann/chriz-easy-bg/issues/3)

The [earlier Windows fix](../patch-acceptance-alpha13-2026-09-07.md) corrected
parsing of the Documents path. EET still depended on a writable shared profile.
In a synthetic Windows game, WeiDU 249 created an ordinary missing folder.
When the destination's parent was blocked but the stock BG2 profile existed,
the settings copy reproduced the reported directory error. The report does
not establish which filesystem condition affected the player's PC.

The staged EET library now routes core's `GET_USER_DIRECTORY` and EET_end's
`USER_DIRECTORY` to `EET\cebg-profile` for setup. Both use the same folder on
retries. The download and extraction cache remain intact. The final private
player profile still gets its installation state from the installed components.
No shared preferences or saves are copied into it.

Using the pinned EET profile sections and a synthetic KEY and TLK, the setup
state advanced from 1 to 2 and WeiDU produced the save translation files for
five inputs. These covered a blocked ancestor, a long path, a missing folder,
existing shared settings and saves, and non-ASCII names with punctuation.
The existing files were unchanged. The opt-in Rust test
`eet_compat_official_source_and_real_weidu_macro_smoke` checks the upstream
library against the pinned WeiDU binary and verifies an unrelated caller.

The old ZIP error gave the same location advice for every failure. The picker
now prefers Downloads, then Desktop, when outside the installation. The final
choice is validated again. A test with an interrupted EET step rejected paths
inside the campaign and recovered the error log in an external ZIP. The
original destination is unknown. Other failures now show the redacted reason.
