# The additional permission for the Apple App Store

**Identifier:** `AGPL-3.0-or-later WITH app-store-exception`

This document is the additional permission of section 7 of the GNU Affero General
Public License version 3 or later. Section 7 allows the licensor to grant one
further permission, and this is that permission. It grants **more** and takes
**nothing away**: the project stays under the AGPL, and the obligation to offer
the source code stays exactly as it is.

## The permission

Provided that you are otherwise in compliance with the GNU Affero General Public
License version 3 or later, you may convey the Covered Software in object code
form through the Apple App Store, and you may combine the Covered Software with
other software under the terms of the Apple App Store's Terms of Service,
provided that the source code of the Covered Software remains available under
the terms of this License at the address stated in the
[README](README.md) of the project.

## Why the permission exists

The terms of the Apple App Store bind every application that is distributed
through it, whatever the licence of that application is — and section 6 of the
AGPL forbids any further restriction on the rights that the licence grants.
Without an additional permission, the two sets of rules stand in each other's
way, and an application under the AGPL cannot be offered in the store.

Two programs solved the same problem in the same way before us:

* **Signal** distributes its clients under the AGPL with the additional
  permission "for submission to Apple App Store"
  (`signal-gpl-3.0-exception`).
* **Nextcloud iOS** does the same with its own wording.

We follow that path. The words above follow the model of Signal; the decision
is ours, and it is written down in
[ADR-0007](docs/adr/ADR-0007-agpl-and-the-apple-app-store.md).

## What it does not change

* The source code of the program stays available, under the AGPL, at the
  address in the README. The app points at that address.
* Every change that we publish stays under the AGPL, including the
  additional permission — a contribution without it cannot be accepted,
  because the permission of section 7 needs the consent of every holder of
  the rights.
* The prohibition of telemetry, of accounts and of advertising stays as it is.
  A permission to distribute the program is not a permission to change what it
  does.
