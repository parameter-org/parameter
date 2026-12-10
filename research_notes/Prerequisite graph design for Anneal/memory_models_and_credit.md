# Memory/scheduling models for spaced repetition and how review credit is shared across related skills

Reading notes on provenance (applies throughout):

- **Read directly (PDF text extracted locally):** Settles & Meeder 2016 (HLR), Choffin et al. 2019 (DAS3H), Käser et al. 2014 (ITS conference precursor of the 2017 TLT paper), Nakagawa et al. 2019 (GKT). Numbers from these are exact.
- **Read through a page summariser:** FSRS wiki, srs-benchmark README, Expertium's benchmark page, fsrs-optimizer README, DataShop format page, Skycak's FIRe essay, Frank Hecker's review of The Math Academy Way. Formulas and numbers were returned as quotes, but I did not see the raw pages; spot-check the benchmark tables before publishing them.
- **Search-snippet only (abstract level):** Lindsey et al. 2014, Cepeda et al. 2006/2008, Bahrick & Hall 1991, Wang & Heffernan 2013, Ostrow et al. 2015, Tabibian et al. 2019, Duolingo Birdbrain, Rohrer & Taylor 2007.
- **Independence:** the srs-benchmark is run by the FSRS developers (open code and data, but not independent). FIRe is described only by its vendor; no independent evaluation was found.

## 1. FSRS: the DSR model, forgetting curve, same-day reviews, benchmark results, required log fields, default-parameter performance

### Takeaway
FSRS is the best-benchmarked open single-item model: three state variables (difficulty, stability, retrievability), a power-law forgetting curve, a separate and much weaker update for same-day reviews, and a fit that needs only card id, timestamp and a 1-4 grade. On about 350M Anki reviews it beats HLR, DASH and Ebisu on calibration, and is beaten only by neural models; even un-fitted default parameters are competitive.

### Cited Findings

**State variables and grades**
- R is "Retrievability (probability of recall)", S is "Stability (interval when R=90%)", and D is in [1, 10]. Grades G are 1 = again, 2 = hard, 3 = good, 4 = easy. — [FSRS wiki, The Algorithm](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- The algorithm page has moved from the fsrs4anki wiki to the awesome-fsrs wiki; the old page cites the two MaiMemo papers (ACM KDD and IEEE TKDE) as the model's origin. — [fsrs4anki wiki](https://github.com/open-spaced-repetition/fsrs4anki/wiki/The-Algorithm)

**Forgetting curve (FSRS-6): power law with a trainable decay, not exponential**
- `R(t,S) = (1 + factor · t/S)^(-w20)`, with `factor = 0.9^(-1/w20) - 1` so that R(S,S) = 90%. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- FSRS-4.5 is described as a minor revision of v4 that changes the forgetting curve's shape; FSRS-6 adds a parameter controlling the curve's flatness. — [srs-benchmark](https://github.com/open-spaced-repetition/srs-benchmark)
- Interval for a desired retention r (FSRS-4.5 form): `I(r,S) = S/FACTOR · (r^(1/DECAY) - 1)`. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)

**Update formulas** (the FSRS-6 section does not restate all of them; version noted per formula)
- Initial stability (v4): `S0(G) = w_(G-1)`. Initial difficulty (FSRS-5): `D0(G) = w4 - e^(w5·(G-1)) + 1`. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- Difficulty update (FSRS-5): `ΔD(G) = -w6·(G-3)`; `D' = D + ΔD·(10-D)/9`; `D'' = w7·D0(4) + (1-w7)·D'` (mean reversion). — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- Stability after successful recall (v4 form): `S'_r = S·(e^w8 · (11-D) · S^(-w9) · (e^(w10·(1-R)) - 1) · w15(if G=2) · w16(if G=4) + 1)`. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- Stability after a lapse (v4 form): `S'_f = w11 · D^(-w12) · ((S+1)^w13 - 1) · e^(w14·(1-R))`. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- FSRS-6 default parameters (w0..w20): [0.212, 1.2931, 2.3065, 8.2956, 6.4133, 0.8334, 3.0194, 0.001, 1.8722, 0.1666, 0.796, 1.4835, 0.0614, 0.2629, 1.6483, 0.6014, 1.8729, 0.5425, 0.0912, 0.0658, 0.1542]. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)

**Same-day (short-term) reviews get their own formula**
- FSRS-6: `S'(S,G) = S · e^(w17·(G-3+w18)) · S^(-w19)`. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- FSRS-5 uses same-day reviews to refine predictions only during training; FSRS-6 improves same-day handling. — [srs-benchmark](https://github.com/open-spaced-repetition/srs-benchmark)

**Benchmark (srs-benchmark README, as of this research)**
- Evaluation set: 9,999 collections and 349,923,850 reviews without same-day reviews; 10,000 collections and 519,296,315 reviews with them. Metrics: log loss and RMSE(bins) for calibration, AUC for discrimination. — [srs-benchmark](https://github.com/open-spaced-repetition/srs-benchmark)
- Without same-day reviews (log loss / RMSE(bins) / AUC; number of parameters in brackets) — [srs-benchmark](https://github.com/open-spaced-repetition/srs-benchmark):

| Model | Log loss | RMSE(bins) | AUC |
|---|---|---|---|
| RWKV-Instant [2,762,884] | 0.2773 | 0.02502 | 0.8329 |
| RWKV-Curve [2,762,884] | 0.3193 | 0.0540 | 0.7683 |
| GRU [503] | 0.3328 | 0.0549 | 0.7324 |
| LSTM [8869] | 0.3332 | 0.05378 | 0.7329 |
| FSRS-6 [21] | 0.3460 | 0.0653 | 0.7034 |
| FSRS-5 [19] | 0.3561 | 0.0742 | 0.7010 |
| FSRS-7 default parameters [0 fitted] | 0.3620 | 0.0910 | 0.7029 |
| FSRS-4.5 [17] | 0.3625 | 0.0764 | 0.6891 |
| DASH [9] | 0.3682 | 0.0838 | 0.6311 |
| DASH[MCM] [9] | 0.3688 | 0.0861 | 0.6343 |
| DASH[ACT-R] [5] | 0.3728 | 0.0886 | 0.6239 |
| AVG (user's mean retention) [0] | 0.3945 | 0.1034 | 0.4997 |
| HLR [3] | 0.4694 | 0.1275 | 0.6369 |
| Ebisu v2 [0] | 0.4989 | 0.1627 | 0.6051 |

- With same-day reviews included: FSRS-6 0.3842 / 0.0985 / 0.6830; FSRS-5 0.4565 / 0.1175 / 0.6761; FSRS-7 default parameters 0.3399 / 0.0895 / 0.7283; DASH 0.3487 / 0.0885 / 0.6533; HLR 0.705 / 0.1715 / 0.6104; LSTM 0.3140 / 0.05200 / 0.7622; RWKV-Instant 0.2660 / 0.03212 / 0.8450. — [srs-benchmark](https://github.com/open-spaced-repetition/srs-benchmark)
- Share of collections where the first model has lower log loss: FSRS-6 (recency) vs Anki SM-2 99.6%; FSRS-6 (recency) vs FSRS-5 88.2%; FSRS-6 optimised vs FSRS-6 default parameters 84.3%. — [Expertium, Benchmark of Spaced Repetition Algorithms](https://expertium.github.io/Benchmark.html)
- SM-2 does not output probabilities; the benchmark's SM-2 entries have extra formulas added to produce them, so the SM-2 comparison is against an adapted model. — [Anki forum thread](https://forums.ankiweb.net/t/fsrs-vs-sm2-in-2-seperate-profiles/52171)
- HLR's AUC on the benchmark is 0.6333 by Expertium's page, "much higher than 0.54" in Duolingo's own paper. — [Expertium](https://expertium.github.io/Benchmark.html)
- The neural models that beat FSRS use more inputs: RWKV uses fractional interval lengths, grades, review duration, note/deck/preset IDs, sibling-card information, hour of day, day of week and number of reviews that day; LSTM uses fractional intervals, same-day reviews and answer time. — [Expertium](https://expertium.github.io/Benchmark.html)

**Log fields FSRS needs**
- Required: `card_id`, `review_time` (millisecond timestamp, UTC), `review_rating` (1-4). Optional: `review_state` (0 New, 1 Learning, 2 Review, 3 Relearning), `review_duration` (ms). Extra: `timezone` (IANA string) and `day_start` (hour 0-23), used to decide where a day boundary falls. — [fsrs-optimizer README](https://github.com/open-spaced-repetition/fsrs-optimizer)
- The public Anki dataset stores card_id, day_offset, rating (1-4), state, duration (ms), elapsed_days and elapsed_seconds. — [anki-revlogs-10k](https://huggingface.co/datasets/open-spaced-repetition/anki-revlogs-10k)

### Inferences
- Anneal's single "strength" is FSRS's S with no D and with an exponential rather than power-law curve. The FSRS lineage moved from exponential to power-law curves and then to a trainable decay, with benchmark gains at each step, so the exponential form is the least-supported part of Anneal's item model.
- Anneal's success multiplier `1 + score·(1-recall)·8` has the same shape as FSRS's `(e^(w10·(1-R)) - 1)` term but lacks the two damping terms FSRS fits: `S^(-w9)` (gains shrink as stability grows) and `(11-D)` (gains shrink for hard items). My arithmetic from the default parameters: at R = 0.9, D = 5, S = 10 days FSRS multiplies S by about 3.2; Anneal multiplies by 1.8 at score 1. At S = 100 days FSRS gives about 2.5. So Anneal is more conservative for young items and has no saturation for old ones.
- Same-day handling is the directly relevant precedent for Anneal's bug. FSRS does not run the main stability formula on a same-day repeat; it uses a separate formula whose default gain for "good" is about `e^(0.5425·0.0912) ≈ 1.05` before the `S^(-0.0658)` damping (my arithmetic), i.e. a few percent at most versus 2-3x for a spaced success. Rapid repeats are worth an order of magnitude less than spaced ones in the fitted model.
- An un-fitted default set is a reasonable starting point for a small file-based tutor: default-parameter FSRS is better calibrated than fitted HLR, Ebisu and the constant baseline, and per-user fitting wins in 84.3% of collections but by a modest margin.
- Anneal's log (timestamp, question id, score in [-1,1]) is sufficient to fit an FSRS-style model if the score can be mapped to grades and if question id maps to a stable memory unit. What it cannot support is the richer models: no duration, no session or day-boundary information, no record of which components an item exercised at the time.

### Gaps
- Per-model SM-2 log loss / RMSE / AUC: the README summary did not list SM-2 rows and Expertium's tables are images. Only the 99.6% superiority figure was retrieved.
- An "FSRS-6 default parameters" row was not found; the README lists FSRS-7 default parameters instead. I did not retrieve any description of what FSRS-7 changes. The with-same-day result where FSRS-7 defaults beat fitted FSRS-6 (0.3399 vs 0.3842) should be checked against the raw README before it is relied on.
- I did not read the KDD 2022 or IEEE TKDE 2023 papers themselves; the DSR description here is from the project wiki.
- From memory, unverified: FSRS-6 implementations clamp the same-day stability change so a "good" or "easy" grade never lowers S. Check the reference code.

## 2. Half-life regression, later Duolingo work, MEMORIZE, DASH and DAS3H: per-skill vs per-item memory and multi-skill items

### Takeaway
The only models in this group that handle one item exercising several skills are the DAS3H family: every tagged skill gets its own time-windowed win/attempt counters with log-diminishing returns, and letting forgetting parameters differ per skill adds 0.03-0.04 AUC. HLR and DASH are single-unit models; HLR is poorly calibrated on independent data.

### Cited Findings

**Half-life regression (Settles & Meeder, ACL 2016)**
- Citation: Burr Settles and Brendan Meeder, "A Trainable Spaced Repetition Model for Language Learning", Proc. 54th ACL, pp. 1848-1858, 2016, DOI 10.18653/v1/P16-1174. — [ACL Anthology](https://aclanthology.org/P16-1174/)
- Model: `p = 2^(-Δ/h)` where Δ is lag since last practice and h the half-life; `ĥ_Θ = 2^(Θ·x)`. Features x are counts of times seen, times correct and times incorrect (square roots worked better than raw counts) plus a sparse indicator per lexeme tag. — [Settles & Meeder 2016 PDF](https://aclanthology.org/P16-1174.pdf)
- The target p is fractional: the unit of data is a student-word session, which "may include multiple exercises reviewing the same word", and p is the proportion of those answered correctly. — [Settles & Meeder 2016 PDF](https://aclanthology.org/P16-1174.pdf)
- Memory is per word (lexeme tag), not per exercise: an exercise is indexed by the lexeme tags it contains. — [Settles & Meeder 2016 PDF](https://aclanthology.org/P16-1174.pdf)
- Results on 12.9 million instances (first 90% train, last 10% test), MAE / AUC / half-life correlation: HLR 0.128 / 0.538 / 0.201; HLR without lexeme features 0.128 / 0.537 / 0.160; Leitner 0.235 / 0.542 / -0.098; Pimsleur 0.445 / 0.510 / -0.132; logistic regression 0.211 / 0.513; constant p̄ = 0.859 gives MAE 0.175. — [Settles & Meeder 2016 PDF](https://aclanthology.org/P16-1174.pdf)
- Abstract claims: error reduced "by 45%+ compared to several baselines" and a 12% gain "in an operational user study". The authors "believe" the model is "at least partially responsible" for 5% month-on-month growth in active users, which is a vendor attribution, not a controlled result. — [Settles & Meeder 2016 PDF](https://aclanthology.org/P16-1174.pdf)
- Independent check: on the Anki benchmark HLR has log loss 0.4694 against 0.3945 for a constant per-user average. — [srs-benchmark](https://github.com/open-spaced-repetition/srs-benchmark)

**Later Duolingo work (Birdbrain, Session Generator)**
- Birdbrain models the probability of a correct response as a function of exercise difficulty and learner ability, updating both by one stochastic-gradient step after each exercise; the Session Generator uses its predictions to choose exercises. Duolingo says its A/B tests show lessons pitched at the right difficulty "consistently helped learners learn more" (vendor claim, no numbers retrieved). — [Duolingo blog](https://blog.duolingo.com/learning-how-to-help-you-learn-introducing-birdbrain)

**MEMORIZE (Tabibian et al., PNAS 2019)**
- Citation: "Enhancing human learning via spaced repetition optimization", PNAS 116(10):3988-3993, 2019, DOI 10.1073/pnas.1815156116; built on marked temporal point processes and stochastic optimal control. A natural experiment on Duolingo data found learners whose schedules resembled MEMORIZE's memorised more effectively than those following heuristic schedules. — [PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC6410796); [project page](https://learning.mpi-sws.org/memorize)

**DASH (Lindsey, Shroyer, Pashler & Mozer, Psychological Science 2014)**
- DASH defines memory strength as jointly dependent on item difficulty, student ability, and the amount, timing and outcome of past study. In a semester-long classroom study, personalised review gave a 16.5% boost in retention on a cumulative post-semester exam over massed study and 10.0% over one-size-fits-all spaced study. — [Lindsey et al. 2014](https://journals.sagepub.com/doi/abs/10.1177/0956797613504302)
- DASH equation as restated by Choffin et al.: `P(Y_s,j,t = 1) = σ(α_s - δ_j + h_θ)` with `h_θ = Σ_w θ_(2w+1)·log(1 + c_s,j,w) - θ_(2w+2)·log(1 + a_s,j,w)`, where c and a are correct answers and attempts by student s on item j inside expanding, non-disjoint time windows w. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- In Lindsey et al.'s setting an item has exactly one knowledge component; similar items were clustered into disjoint components. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)

**DAS3H (Choffin, Popineau, Bourda & Vie, EDM 2019)**
- Citation: "DAS3H: Modeling Student Learning and Forgetting for Optimally Scheduling Distributed Practice of Skills", EDM 2019, arXiv:1905.06873. — [arXiv](https://arxiv.org/abs/1905.06873)
- Model (d = 0): `P(Y_s,j,t = 1) = σ(α_s - δ_j + Σ_(k∈KC(j)) β_k + h_θ)`, with `h_θ = Σ_(k∈KC(j)) Σ_w θ_(k,2w+1)·log(1 + c_s,k,w) - θ_(k,2w+2)·log(1 + a_s,k,w)`. "Intuitively, h_θ can be seen as a sum of memory strengths, one for each skill involved in item j." Item-skill links come from a binary q-matrix. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- Time windows are {1/24, 1, 7, 30, +∞} days, the same as Lindsey et al. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- The authors reject collapsing each skill combination into a new skill because that model could not capture similarity between items sharing all but one skill; the multi-skill representation "allows to account for knowledge transfer from one item to another". — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- AUC, mean of 5 folds, best embedding dimension per model — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873):

| Dataset | DAS3H | DASH | IRT | PFA | AFM |
|---|---|---|---|---|---|
| Algebra 2005-2006 | 0.826 ± 0.003 | 0.775 ± 0.005 | 0.771 ± 0.007 | 0.744 ± 0.004 | 0.707 ± 0.005 |
| Bridge to Algebra 2006-2007 | 0.791 ± 0.005 | 0.749 ± 0.002 | 0.747 ± 0.002 | 0.746 ± 0.003 | 0.706 ± 0.002 |
| ASSISTments 2012-2013 | 0.744 ± 0.002 | 0.703 ± 0.002 | 0.702 ± 0.001 | 0.669 ± 0.002 | 0.610 ± 0.001 |

- Per-skill forgetting parameters matter: DAS3H_1p, where all skills share the window parameters, scores 0.757 / 0.789 / 0.701 (bridge06 / algebra05 / assist12, d = 0) against 0.790 / 0.826 / 0.739 for full DAS3H. "The AUC gain varies between +0.03 and +0.04. This suggests that some skills have significantly different learning and forgetting curves." — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- Per-item vs per-skill history makes no difference when items have one skill: on ASSISTments 2012-2013 DASH[items] 0.703 ± 0.002 vs DASH[KC] 0.702 ± 0.001, "comparable performance". — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- Example of per-skill variation: probability of a correct answer drops 1.15% when one win leaves a time window for a slow-decaying skill (shading an area) and 2.74% for applying exponents. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- Conclusion: "incorporating both item-skill relationships and forgetting effect improves over student models" that use only one. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)

### Inferences
- DAS3H is the closest published, evaluated analogue of Anneal's implicit credit, and it differs in three ways. Credit is unweighted (every tagged skill gets a full win and a full attempt; no edge fractions). Credit is logged as an event with its own timestamp on each skill, so recency is updated for every skill the item touches. Returns diminish as `log(1 + count)` inside each window, so three wins within an hour add far less than three wins spread over the day, week and month windows.
- DAS3H tags are flat, not a prerequisite graph. It supports "an attempt on a composite item is evidence about each component", not "credit flows along encompassing edges with fractional weights". No evaluated model with fractional edge weights was found.
- The +0.03 to +0.04 AUC from per-skill parameters is evidence that a single global growth constant (Anneal's 8 and 0.45) leaves accuracy on the table once there is enough data per component.
- HLR's fractional session target is precedent for a non-binary score, but its count-only features ignore the spacing of past reviews, which is the likely reason it calibrates worse than a constant on Anki data.

### Gaps
- MEMORIZE's formulas were not retrieved (PMC blocked the fetch). From memory, unverified: the optimal reviewing intensity is proportional to 1 - m(t), i.e. `u(t) = q^(-1/2)·(1 - m(t))`, on an exponential-forgetting model whose forgetting rate is scaled down on success and up on failure.
- Lindsey et al.'s full text and Mozer & Lindsey's DASH chapter were not read; the DASH equation is quoted via Choffin et al.
- No public technical paper on Birdbrain's handling of related skills was found; the blog is the only source.

## 3. Math Academy FIRe (Fractional Implicit Repetition)

### Takeaway
FIRe is the only documented production system that pushes fractional review credit through weighted "encompassing" edges: passes flow down to components, failures flow up to dependents, credit is discounted when the recipient's memory is still high, and implicit credit is discarded entirely for student-topic pairs learning slower than normal. The exact discount and combination rules are proprietary and there is no independent evaluation.

### Cited Findings

**Mechanism**
- Repetitions on advanced topics "trickle down" implicitly to simpler topics through encompassing relationships, multiple layers deep. A passed review rewards the simpler topics it encompasses; a failed review on a simpler topic penalises the advanced topics that depend on it. — [Skycak, Individualized Spaced Repetition in Hierarchical Knowledge Structures](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- "Credit travels downwards through the knowledge graph like lightning bolts. Penalties travel upwards through the knowledge graph like growing trees." — The Math Academy Way, quoted by [Frank Hecker](https://frankhecker.com/2025/02/14/math-academy-part-7/)
- Edge weights are the fraction of the simpler topic practised inside the advanced one; "the magnitude of the weight represents the magnitude of the implicit repetition credit". Full encompassings form a "trunk" along which repetitions pass unhindered; partial ones make credit fade out. — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- Example weights: integration by parts gives polynomial integration 1.0, exponential 0.5 and trigonometric 0.2 because about 20% of its problems involve trig. — The Math Academy Way, summarised by [Hecker](https://frankhecker.com/2025/02/14/math-academy-part-7/)
- Weights are set by a domain expert only for direct and key prerequisite edges; all weights not computed during repetition flow are assumed zero. Some direct prerequisites have weight zero (conceptual familiarity needed, not practice). — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- FIRe runs on a separate encompassing graph, not the prerequisite graph, because "prerequisites are not necessarily activated". — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)

**State and update equations (published "high-level structure" only)**
- `repNum → max(0, repNum + speed · decay^failed · rawDelta)` and `memory → max(0, memory + rawDelta) · (0.5)^(days / interval)`, where days is "how many days it's been since the previous repetition" and interval is "the ideal number of days to be spaced between repetition repNum and repetition repNum+1". — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- "rawDelta is positive if the repetition was passed and negative if failed"; its size grows with the quality of a pass or the badness of a fail. — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- decay starts at 1 and grows when memory is severely low (a review taken long after its interval), which multiplies the penalty for an overdue failure. — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/); [Hecker](https://frankhecker.com/2025/02/14/math-academy-part-7/)
- The essay states "the specific implementation is proprietary". — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)

**Early-repetition discount**
- "The magnitude of rawDelta is also discounted if the repetition was completed early relative to the desired" interval, i.e. if memory is sufficiently high; "memory is also used to discount a repetition when it is too early to count for full credit". — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- The discount is motivated by implicit credit specifically: simpler topics receive many implicit repetitions and "these repetitions are often too early to count for full credit towards the next repetition". — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- The book "does not present the exact algorithm" for this partial credit. — [Hecker](https://frankhecker.com/2025/02/14/math-academy-part-7/)

**Does implicit credit reset the review clock?**
- Skycak's essay does not say whether implicit credit updates memory or the days-since-last-repetition. — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- Hecker's reading of the book is that implicit reviews update both repNum and memory for the prerequisite topics, using a value "discounted from the full value". — [Hecker](https://frankhecker.com/2025/02/14/math-academy-part-7/)

**Penalties**
- A failed review penalises the topic and its higher-level dependents, with discounting. The essay states fractional weights for credit but does not say explicitly whether the same weights scale penalties. — [Hecker](https://frankhecker.com/2025/02/14/math-academy-part-7/); [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)

**Safeguards against a foundation being maintained only implicitly**
- Student-topic learning speed is a ratio of student ability to topic difficulty and scales how much a repetition counts. When speed is below 1, "it's best to discard all incoming implicit repetition credit and instead force explicit reviews". — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- A due repetition is not deferred: "we're not going to wait for an 'implicit knock-out' opportunity to open up"; the student gets an explicit review. — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- If a student fails a lesson twice without progress, remedial tasks target the prerequisites where they got stuck. — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)

**Repetition compression**
- Review selection picks tasks whose implicit repetitions cover other due reviews; "the more encompassings there are, the fewer explicit reviews are actually required". — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)

**What is unspecified, per an outside reader**
- Not given in the book: the discount function, what counts as a large graph distance, how weights are assigned in practice, the growth of the delay term. repNum "should not be interpreted as a literal count". Multiplying weights along a chain (0.5 × 0.4 = 0.2) is Hecker's inference, not the book's statement. — [Hecker](https://frankhecker.com/2025/02/14/math-academy-part-7/)

### Inferences
- Anneal's anomaly follows from the one place it departs from FIRe. Anneal already has FIRe's early-repetition discount, in the form of the `(1 - recall)` factor. But because implicit credit does not move the prerequisite's last-review time, the prerequisite's recall is not refreshed, so the discount never engages for the second and third implicit credits. Worked example with edge fraction 1, score 1 and prerequisite recall at 0.9: each implicit success multiplies strength by 1 + 0.1·8 = 1.8, so three quick successes give 1.8³ ≈ 5.8x. Three explicit reviews in quick succession give 1.8x, then about 1.0x twice, because the first one resets recall to about 1. FIRe's published memory equation adds rawDelta to memory on every repetition, so by Hecker's reading the second implicit repetition sees a higher memory and is discounted.
- The literature supports two repairs, which can be combined: (a) make implicit credit advance the recipient's clock in proportion to the credit (FIRe's additive memory update; DAS3H's per-skill event timestamps); (b) make gain depend on spacing since the last credit of any kind (FSRS's separate same-day formula; DAS3H's log-diminishing counts per time window). Either one makes three massed successes worth little more than one.
- Anneal's failure rule `1 + score·(2 - recall)·0.45` propagated to dependents matches FIRe's direction. FIRe adds one idea Anneal lacks: an overdue failure is penalised more (the decay term).
- FIRe's speed < 1 rule is a direct answer to "a foundation maintained only implicitly": implicit credit is a privilege of components the learner demonstrably handles well. Anneal can approximate this without a speed estimate by refusing implicit credit to a component with a recent explicit failure, or by capping the share of a component's strength growth that may come from implicit credit before an explicit review is required.
- FIRe is a vendor design with no published accuracy numbers. It is evidence that the design is workable at production scale, not that fractional propagation predicts recall better than alternatives.

### Gaps
- The Math Academy Way PDF (https://justinmath.com/files/the-math-academy-way.pdf) was not read directly; book content here is via Hecker's review. The gwern.net mirror of the essay returned truncated content.
- Not found in any public source: the discount function, how credit over multiple paths to the same topic is combined (max or sum), whether penalties use the same fractional weights, and whether implicit credit resets "days" fully, partly or not at all.
- No independent replication or benchmark of FIRe was found.

## 4. Other evidence on implicit/embedded review and on massed vs spaced repetitions

### Takeaway
Observational evidence (Bahrick) says continued use in later courses maintains earlier maths for decades, and the spacing literature says repetitions bunched together are worth much less than spaced ones. Neither gives a quantitative transfer rate from a composite skill to its components.

### Cited Findings
- Bahrick & Hall (1991), "Lifetime maintenance of high school mathematics content", Journal of Experimental Psychology: General 120, 20-33: people who took college maths at or above calculus retained high-school algebra with minimal loss for half a century, while those with equal high-school performance who took no college maths fell to near-chance levels over the same period. — [Willingham, American Educator](https://aft.org/node/10659)
- The study tested 1,726 individuals on algebra and plane geometry; Bahrick's recommendation was to increase the share of higher-level course content that is also taught in lower-level courses. — [Education Week, 1991](https://www.edweek.org/education/psychologist-examines-retention-of-mathematical-knowledge/1991/01)
- Cepeda, Pashler, Vul, Wixted & Rohrer (2006), Psychological Bulletin: a synthesis of 839 assessments of distributed practice in 317 experiments from 184 articles; the inter-study interval producing maximal retention increased as the retention interval increased. — [PubMed](https://pubmed.ncbi.nlm.nih.gov/16719566/)
- Cepeda et al. (2008), Psychological Science 19(11): at any test delay, increasing the gap first raised then gradually lowered final performance; the optimal gap fell from about 20-40% of a 1-week test delay to about 5-10% of a 1-year delay. — [PubMed](https://pubmed.ncbi.nlm.nih.gov/19076480/)
- Rohrer & Taylor (2007), "The shuffling of mathematics problems improves learning", Instructional Science: two experiments in which spacing practice sets a week apart, and mixing problem types within a set, improved later test performance on mathematics problems. — [Rohrer & Taylor 2007](https://doi.org/10.1007/S11251-007-9015-8)
- How fitted models treat same-session repeats: FSRS uses a separate short-term stability formula; DASH/DAS3H count attempts in a 1-hour window with log-diminishing returns; HLR collapses all exercises on a word in a session into one data point with a fractional recall rate. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm); [Choffin et al. 2019](https://arxiv.org/abs/1905.06873); [Settles & Meeder 2016](https://aclanthology.org/P16-1174.pdf)
- Lindsey et al. (2014) compared time-matched schedules in a real course: personalised spaced review beat massed study by 16.5% on a cumulative exam. — [Lindsey et al. 2014](https://journals.sagepub.com/doi/abs/10.1177/0956797613504302)

### Inferences
- Bahrick supports the existence of implicit maintenance (using algebra inside calculus keeps algebra alive) but is correlational: students who continue to calculus are self-selected, although the comparison was matched on high-school performance. It gives no per-exposure transfer fraction, so Anneal's edge weights remain a design judgement, as they are in FIRe.
- Every fitted model in these notes treats within-session repeats as worth far less than spaced ones, by one of three mechanisms: a separate weak update (FSRS), log-diminishing counts in a short window (DASH/DAS3H), or collapsing the session to one observation (HLR). Collapsing is the simplest for Anneal: treat all credit a component receives within a session, explicit or implicit, as one review with an aggregate score.
- The spacing results imply that an implicit repetition arriving when the component's recall is still near 1 should count for little, and one arriving near the due point should count nearly in full. That is exactly the `(1 - recall)` weighting, provided recall is recomputed after each credit.

### Gaps
- Bahrick & Hall's paper and abstract were not read directly (PubMed search returned nothing); findings are from secondary summaries.
- No controlled experiment was found that measures whether practising a composite skill maintains a component as well as direct practice of the component, or at what rate. Mayfield & Chase (2002) on cumulative practice was searched for and not retrieved.
- Percent-recall effect sizes from Cepeda 2006 were not retrieved.

## 5. Knowledge-tracing models with prerequisite or graph structure

### Takeaway
Graph-structured models do predict better than independent-skill models, but the size depends on the baseline: large against plain BKT in hierarchical domains (AUC about 0.60 to 0.70), small against deep sequence models (AUC +0.014 to +0.018). The gain is smaller where the domain is less hierarchical.

### Cited Findings
- Käser, Klingler, Schwing & Gross, "Beyond Knowledge Tracing: Modeling Skill Topologies with Dynamic Bayesian Networks" (ITS 2014): dynamic Bayesian networks encoding skill hierarchies, fitted with constrained log-linear optimisation, on five data sets with up to 7,000 students; "even simple skill hierarchies lead to significant improvements in prediction accuracy of up to 10% over BKT across all learning domains". — [Käser et al. 2014](https://www.cs.toronto.edu/~aschwing/KaeserEtAl_ITS2014.pdf)
- First experiment: classification error improved 11.4% (0.3141 to 0.2783), RMSE 3.8% (0.4550 to 0.4378), AUC 0.5975 to 0.7093. Second (subtraction): RMSE 3.5% (0.4368 to 0.4215), AUC 0.5996 to 0.6916. Third: RMSE 6.3% (0.4530 to 0.4244), AUC 0.5039 to 0.7007. Fourth: RMSE 3.7% (from 0.3379), AUC 0.5991 to 0.7007. — [Käser et al. 2014](https://www.cs.toronto.edu/~aschwing/KaeserEtAl_ITS2014.pdf)
- In the least hierarchical domain (spelling) the gain is small: RMSE down 0.7% (0.4504 to 0.4472), best AUC 0.5804 against 0.5029, no significant change in classification error. "Adding skill topologies has a much smaller benefit for learning domains that are less hierarchical in nature." — [Käser et al. 2014](https://www.cs.toronto.edu/~aschwing/KaeserEtAl_ITS2014.pdf)
- The journal version is Käser, Klingler, Schwing & Gross, "Dynamic Bayesian Networks for Student Modeling", IEEE Transactions on Learning Technologies 10, 450-462, 2017; it adds comparisons with other student models and an analysis of the effect on instructional policies. — [EPFL Infoscience](https://infoscience.epfl.ch/record/278658)
- Nakagawa, Iwasawa & Matsuo, "Graph-based Knowledge Tracing" (2019): AUC on ASSISTments 2009-2010 is DKT 0.709, DKVMN 0.710, GKT variants 0.719-0.723; on KDDCup Bridge to Algebra 2006-2007 DKT 0.751, DKVMN 0.753, GKT variants 0.762-0.769. Even a dense (fully connected) graph scores 0.722 / 0.762. The best graph type differed between datasets and the authors say "further experiments over various datasets are needed". — [Nakagawa et al. 2019](https://rlgm.github.io/papers/70.pdf)
- GKT updates the knowledge state of related concepts only, whereas DKT updates all concepts through one hidden state. — [Nakagawa et al. 2019](https://rlgm.github.io/papers/70.pdf)
- Third-party reproductions show a similar small margin: DKT 78.34 vs GKT 78.98 AUC on ASSIST09. — [MAGE-KT](https://arxiv.org/pdf/2601.16886)
- Flat multi-skill tagging plus forgetting gives a larger gain than graph structure does over deep models: DAS3H beats DASH and IRT by 0.04-0.05 AUC on three datasets. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)

### Inferences
- The prediction gain from structure comes mostly from sharing evidence between related skills, not from the exact topology: GKT's dense graph captures most of the gain, and DAS3H gets a bigger gain from flat tags. For Anneal this argues for propagating evidence along edges (which it does) and against investing heavily in precise edge weights before there is data to fit them.
- Käser's models propagate belief about mastery (a latent state), not review credit. A failed prerequisite lowers the predicted probability on the dependent, which is the same direction as Anneal's and FIRe's upward failure propagation, and here it has measured support.
- None of these graph models include forgetting or spacing. No published model was found that combines a prerequisite graph with a stability-style memory per node and evaluates it. Anneal's combination is plausible but unbenchmarked; that is a reason to log enough to test it later.

### Gaps
- The 2017 TLT paper's own tables were not retrieved; numbers are from the 2014 conference paper by the same authors.
- SKT (structure-based knowledge tracing), prerequisite-aware PFA and Pelánek's surveys were not retrieved.
- The GKT PDF is hosted on the ICLR 2019 Representation Learning on Graphs and Manifolds workshop site and its header reads "Published as a conference paper at ICLR 2019"; confirm the venue before citing it as a main-conference paper.

## 6. What to log per attempt so future model fitting stays possible

### Takeaway
Three fields (unit id, timestamp, grade) are the minimum for FSRS, but every stronger model uses more: duration, session or day boundaries, the skill tags of the item at the time, and hint or attempt detail. Anneal's log is missing all of these and, critically, does not record which components an attempt credited.

### Cited Findings
- FSRS optimiser: required `card_id`, `review_time` (ms, UTC), `review_rating` (1-4); optional `review_state` and `review_duration`; plus `timezone` and `day_start` so reviews are assigned to the right day. — [fsrs-optimizer README](https://github.com/open-spaced-repetition/fsrs-optimizer)
- The Anki research dataset keeps both `elapsed_days` and `elapsed_seconds` per review, plus duration in ms and card state. — [anki-revlogs-10k](https://huggingface.co/datasets/open-spaced-repetition/anki-revlogs-10k)
- The best-performing benchmark models use review duration, fractional (sub-day) intervals, same-day reviews, deck and sibling-card identity, hour of day, day of week and the count of reviews that day. — [Expertium](https://expertium.github.io/Benchmark.html)
- DataShop's transaction format requires Anon Student Id, Session Id, Time, a Level column and Problem Name, plus at least one of Step Name / Selection / Action per row. Optional columns include Time Zone, Student Response Type (e.g. ATTEMPT, HINT_REQUEST), Tutor Response Type, Problem View (times the student has seen this problem), Problem Start Time, Outcome (CORRECT, INCORRECT or HINT), Input, Feedback Text, Help Level, Total Num Hints, Condition Name/Type, one or more KC (model) columns, and custom fields. — [DataShop tab-delimited format](https://pslcdatashop.web.cmu.edu/help?page=importFormatTd)
- DataShop allows several KC-model columns on the same transaction, so the same log can be re-analysed under different skill decompositions. — [DataShop tab-delimited format](https://pslcdatashop.web.cmu.edu/help?page=importFormatTd)
- DAS3H needs, per attempt: student, item, timestamp, binary outcome and the set of skills the item involves. — [Choffin et al. 2019](https://arxiv.org/abs/1905.06873)
- HLR needs, per student-word session: lag since last practice, counts of prior correct and incorrect, and the within-session proportion correct. — [Settles & Meeder 2016](https://aclanthology.org/P16-1174.pdf)

### Inferences
- Recommended fields for Anneal's attempt log, each tied to a model that needs it:
  1. Timestamp with timezone offset (FSRS day boundaries; sub-day intervals for the neural models).
  2. Question id plus a content hash or version (so an edited question is not treated as the same item).
  3. The component ids and edge weights the attempt was credited to, as they stood at the time (DAS3H's q-matrix; DataShop's KC columns). Without this, a later graph edit silently rewrites history and no multi-skill model can be fitted.
  4. Raw score, plus the raw evidence the score was derived from where available: number of attempts, hints or reveals used, whether the answer was self-graded or machine-graded (DataShop Outcome / Help Level; partial-credit work in section 7).
  5. Response duration in ms (FSRS optional field; used by LSTM and RWKV).
  6. Session id (HLR's session aggregation; same-day handling in FSRS; DataShop requires it).
  7. Whether the attempt was a scheduled review, new material, or learner-initiated, and the scheduler's predicted recall at the time (FSRS `review_state`; storing the prediction makes calibration checks trivial).
- Derived state (strength, last-review time, implicit credit applied) should be recomputable from the log alone. Logging implicit credit as derived, not as events, keeps the propagation rule changeable after the fact.
- Because Anneal is file-based and single-user, an append-only JSONL log with these fields is cheap and matches the FSRS and DataShop shapes closely enough to convert.

### Gaps
- xAPI was not researched (no source fetched). From memory, unverified: an xAPI statement carries actor, verb, object, a result with score (scaled/raw/min/max), success, completion, response and duration, plus context and timestamp.
- No source states a minimum number of reviews needed for a stable FSRS fit; the optimiser README does not give one.

## 7. Binary correct/incorrect vs graded or partial-credit scores

### Takeaway
Graded input helps a little and costs nothing to store: FSRS conditions its updates on four grades, HLR fits a fractional session score, and partial credit derived from hints and attempts improved knowledge tracing in ASSISTments. The evidence is for a few ordered levels derived from behaviour, not for a fine continuous scale.

### Cited Findings
- FSRS uses four grades and they enter the model in several places: initial stability is a separate parameter per first grade, difficulty moves by `-w6·(G-3)`, "hard" and "easy" scale the stability gain by w15 and w16, and the same-day formula depends on G. Default w15 = 0.6014 and w16 = 1.8729. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- In FSRS the pass/fail boundary is still binary: grade 1 ("again") is a lapse and triggers the post-lapse stability formula; grades 2-4 use the success formula. — [FSRS wiki](https://github.com/open-spaced-repetition/awesome-fsrs/wiki/The-Algorithm)
- Benchmark evaluation is on a binary outcome (recall vs lapse) even though grades are used as inputs. — [srs-benchmark](https://github.com/open-spaced-repetition/srs-benchmark)
- HLR's regression target is the proportion of a word's exercises answered correctly in a session. — [Settles & Meeder 2016](https://aclanthology.org/P16-1174.pdf)
- Wang & Heffernan (AIED 2013) extended Knowledge Tracing to accept partial credit as input and report that the partial-credit model outperformed standard KT "reliably" on real data, using "a simple (non-optimized) method for assigning partial credit". — [Wang & Heffernan 2013](https://link.springer.com/doi/10.1007/978-3-642-39112-5_19)
- Ostrow, Donnelly & Heffernan (EDM 2015) grid-searched 441 partial-credit schemes in ASSISTments, varying per-hint and per-attempt penalties, to find the scoring that best predicts next-problem correctness; ASSISTments otherwise records binary correctness of the first attempt. — [Ostrow et al. 2015](https://www.educationaldatamining.org/EDM2015/proceedings/short404-407.pdf)
- FIRe scales rawDelta by the quality of a pass or the badness of a fail. — [Skycak](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)

### Inferences
- Anneal's signed score in [-1, 1] is compatible with all of these, but the fitted models use it in a specific way: a hard pass/fail threshold selects the update rule, and the grade then modulates the size. Anneal already does this (sign selects the formula, magnitude scales it). The FSRS defaults suggest the modulation is large: a "hard" pass earns about 0.6 of the stability gain of "good" and "easy" about 1.9.
- For later fitting, a continuous score should be mappable to 3-4 ordered bins, and the raw ingredients (attempts, hints, reveals) should be logged alongside it, since Ostrow et al. show the best mapping from those ingredients to a score is itself something to fit.
- A score of exactly 0 in Anneal produces no update at all in either formula. In FSRS terms every review is either a lapse or a success; an attempt that leaves state untouched but is also not logged as a review event is a silent gap in the history. Decide explicitly whether score 0 resets the clock.

### Gaps
- Effect sizes for partial credit (how much AUC or RMSE improves over binary KT) were not retrieved; the Wang & Heffernan and Ostrow papers were seen only as abstracts or snippets.
- From memory, unverified: the srs-benchmark includes a binary-grade FSRS variant that performs slightly worse than four-grade FSRS. This would be the cleanest direct measurement and is worth checking in the README.
