# ADR-0007 — The AGPL and the Apple App Store

**Status:** accepted
**Date:** 2026-12-10
**Owner role:** Product Manager, confirmed by the Lead instance
**Related requirement IDs:** FR-06, FR-158, FR-163

## Context

The project shipped under `MIT OR Apache-2.0` — a promise that anybody may take the code,
use it, change it and sell it, and that nobody may be forced to publish a change.

In December 2026 the owner found another file manager in Rust: **Arke**, by Koimsurai
(<https://github.com/Koimsurai/Arke>). It renders on the GPU, is written in Rust and is much
faster than the file explorer of Windows — twenty thousand files into the bin in two tenths of
a second, a folder of a hundred thousand files in seven tenths, a hundred and twenty-eight
megabytes of memory at rest. It stands under the **GNU AGPL version 3**, and the owner decided
that the project may take from it — openly, with the thanks in the readme.

Three facts decide the shape of this ADR.

First, the licence. The AGPL and the promise of `MIT OR Apache-2.0` do not live side by side:
code under the AGPL may only be combined with other code under terms that keep the AGPL. A
project that wants to take from Arke and to keep the old promise has to choose one.

Second, the store. The terms of the Apple App Store bind every application that is
distributed through it, whatever the licence of that application is, and section 6 of the AGPL
forbids any further restriction on the rights the licence grants. The two sets of rules
therefore stand in each other's way — this is the conflict that made VLC leave the store and
come back under a different licence. The way out is section 7 of the AGPL: it allows the
licensor to grant one further permission, and it grants **more** and takes **nothing away**.
Signal and Nextcloud iOS use that path.

Third, the yield. Arke's interface is built with another framework than ours, so most of its
lines are of no use here. The parts that make it fast — the index of the master file table and
the integration of the shell — are specific to Windows, and the product's first system is
macOS. The yield is therefore not in the code but in the **method of the measurement**: the
scenarios of Arke are ours to measure and its numbers are ours to compare with.

## Decision

1. The project stands under **AGPL-3.0-or-later** from this ADR on. The licence field of every
   manifest of the workspace says `AGPL-3.0-or-later`.
2. The additional permission of section 7 is adopted: the program may be conveyed in object
   code form through the Apple App Store and may be combined with other software under the
   terms of that store, as long as the source code stays available under the AGPL at the address
   in the readme. The words are in
   [`LICENSE-APP-STORE-EXCEPTION.md`](../../LICENSE-APP-STORE-EXCEPTION.md).
3. The additional permission needs the consent of every holder of the rights. A contribution
   is therefore only accepted if it comes under the AGPL **including** that permission; the
   `CONTRIBUTING.md` says so, and the signature of the contributor covers it.
4. The source code stays available under the AGPL, and the application points at the address.
   Nothing about the prohibition of telemetry, of accounts and of advertising changes.
5. The scenarios of Arke become our own performance goals: twenty thousand files into the
   bin, a folder with a hundred thousand files, and the memory at rest. They are measured by
   us, with our own numbers, and compared with the numbers of Arke in the documentation.
6. What we take from Arke is named in the readme, with the author, the licence and the place.
   What we do not take is named too — the interface of Arke is not ours, and its index of the
   master file table is not a thing this product wants: the product does not index in the
   background, and it never will.

## Consequences

* The promise of the old licence is gone. Whoever changes the program and distributes it owes
  the source code under the AGPL. This is the price of the door that Arke opened, and the
  owner pays it knowingly.
* The application in the Apple App Store is possible, and it stays free for the user. The
  store costs a yearly fee, and that is not a licence question.
* The dependencies stay free of copyleft. The allow-list of `deny.toml` still holds no GPL and
  no AGPL — that rule is about the code we *use*, not about the licence of the project itself.
* The yield of Arke is the measurement, not the code. The benchmark of the twenty thousand
  files becomes a goal of the project, and the number of Arke is the value to beat.

## Alternatives considered

* **Keep `MIT OR Apache-2.0` and take nothing from Arke.** Rejected by the owner: the
  point of finding the project was to take from it.
* **Take from Arke without changing the licence.** Not possible: it is a licence question, not
  a matter of care.
* **Re-license to the AGPL and put the iPadOS version out of the store.** Rejected: the store
  is the way the product reaches the users of iPadOS.
* **Wait for Arke to re-license.** The owner did not choose to wait; the measurement is
  available today, and the licence of Arke is the author's own decision.
