---
title: Not in the protocol
description: Decisions written down for audit. The library does not implement them.
---

These items came up while the protocol was being separated from the scheduler. They are not requirements, and `crates/anneal-core` does not implement them. The [protocol](/protocol/) is the course folder, the attempt log, and the app rules as they stand.

Question identity is the question's path, `topic/stem`. That is part of the protocol. A course-wide identity is not.

## A course identity before composition

A course is the directory the app was given. Topic ids are local to that directory. Nothing in the folder names the course, and nothing pins another course under a `deps/` directory. Composing two courses would need an identity that survives a rename of the checkout. That identity is not in this repository.

## A probe that does not write an attempt

Every line in the log updates a memory. A `requires` edge can hide a counterexample, because the locked topic is never presented, so the log never records a failure on it. A scored probe that is not appended would let someone test the edge without teaching the topic. The library has no such record. `a_false_order_is_invisible_until_a_probe_bypasses_the_gate` shows the gap. It does not add the probe.
