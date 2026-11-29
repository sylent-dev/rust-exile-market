# Code signing

How the Windows executable gets signed, the rules of the service chosen, and the risks the owner accepts. Read by step 21a of [roadmap.md](../roadmap.md).

## Why

Windows warns before running an unsigned executable it doesn't know. Smart App Control goes further: while it is on, it runs no unsigned application at all, with no exception for one of them (Microsoft's page, read on 2026-11-28; on the owner's laptop it blocked `exile-market.exe` until it was turned off). Signing is the only fix for the players who keep it on. A signature names a publisher, but the SmartScreen alert remains until enough players have downloaded the file. An EV certificate no longer skips that wait.

## The options, compared on 2026-11-08, 2026-11-28 and 2026-11-29

- **SignPath Foundation** (chosen, owner, 2026-11-29): free for open-source projects; the certificate is issued to the foundation, which is shown as the publisher, and the product name in the executable stays the project's.
- **Certum Open Source** (set aside, owner, 2026-11-29): €69 on its shop on 2026-11-28, a cryptographic card and its reader sent by post; the certificate names "Open Source Developer" and the owner's legal name, and is revoked if the software is sold. The card being physical, every release would be signed by hand on the owner's machine, not in `release.yml`. No reputation asked, so it is the fallback if SignPath refuses.
- **An OV certificate**: about $130 to $530 a year.
- **Azure Artifact Signing** (formerly Trusted Signing): closed to the owner. Its quickstart, updated on 2026-11-20 and read on 2026-11-29, says "Individual developers must be located in the United States or Canada".

## Rules of the SignPath Foundation

Read on 2026-11-29 at <https://signpath.org/terms> (its code of conduct is marked "Draft"):

- An OSI-approved license without commercial dual-licensing (GPL-3.0 here), no proprietary code, no malware or unwanted programs, no hacking tools.
- The project actively maintained, and already released in the form to be signed (the archives of the GitHub releases).
- Only the team's own projects and binaries, the team owning the repository and maintaining every source file and build script; the configuration of the CI counts as source code.
- Multi-factor authentication for every member, on SignPath and on GitHub (the owner's GitHub account has an authenticator app and SMS configured, 2026-11-29).
- The roles of the team: authors, reviewers, approvers. The owner alone holds all three (owner, 2026-11-29).
- Each signing request approved by hand by a member of the team. The binaries must be built from the source in a verifiable way: SignPath checks that each signed file is an automated build of the repository.
- The product name and version set in the metadata of the file, and enforced by its configuration.
- The home page and the download page say "Code signing policy" (a heading or a link to a page of its own) and "Free code signing provided by SignPath.io, certificate by SignPath Foundation", linking to <https://about.signpath.io> and <https://signpath.org>; they list the roles and their members, and give a privacy statement or a link to a privacy policy. A program that sends data to systems it doesn't name must describe that in its privacy policy. Exile Market names the systems it calls: poe2scout, the trade site, and GitHub for the update notice; a bug report opens the issue form of GitHub in the player's browser, and the player sends it.
- The foundation takes no liability, and may revoke the certificate if the terms are broken.
- For an executable, "a certain verifiable reputation", checked before acceptance, with no numbers given.

## The application form

Read on 2026-11-29 at <https://signpath.org/apply> (a HubSpot form, shown by JavaScript): the project name, the repository, the home page and the download page (which must mention SignPath), the privacy policy, a Wikipedia page (optional), a tagline, a category (Gaming), a description, the type of maintainer (Individual maintainer(s)), the build system (GitHub Actions), the owner's name and email, how SignPath was found, and **Reputation**, required: "Provide links or information showing that your project is widely used or trusted", such as media coverage, blog posts, download statistics, GitHub insights or community discussions. The pages don't say whether a refused project may apply again.

## Risks accepted by the owner (2026-11-29)

- **Reputation, and so the date.** Measured on 2026-11-29: 1 star, no fork, 24 downloads of the Windows archive across seven versions, one player outside the team (3 issues). An application now would likely be refused, so it waits for the post on Reddit, 2 to 4 days after Path of Exile 2 1.0 (2026-12-11), with the thread, the Discord and the downloads of 1.0 to show. Until the signature ships, the players of 1.0 who keep Smart App Control on can't run the application. The README says so.
- **The acceptance delay** is SignPath's, at its discretion.
- **The publisher** shown by Windows is SignPath Foundation, not the project.
- **A revocation** of the certificate for a breach of the terms would make the signed releases untrusted.
