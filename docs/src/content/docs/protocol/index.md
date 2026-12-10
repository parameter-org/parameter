---
title: Protocol
description: The three documents a course, a log, and an app have to match.
---

Three documents are the protocol:

- [Course layout](/protocol/graph/) is the shared folder.
- [Attempts](/protocol/attempts/) is the private log.
- [App](/protocol/app/) is how a program loads that folder, replays that log, grades an answer, and appends a line.

`crates/anneal-core` is the reference for all three. The desktop app follows them. A second app conforms when, given the same folder, the same log, the same clock, and the same retention target, it returns the same memory and the same next question, and it appends attempts in the form the log page describes.

The [scheduler](/design/scheduler/) argues for this shape. Where that essay and these pages disagree, these pages are the ones the library implements.

These are not part of the protocol. They are listed in [Not in the protocol](/design/open/) so they can be audited:

- an identity for a course before two courses are composed
- a scored probe that is not written into the attempt log
