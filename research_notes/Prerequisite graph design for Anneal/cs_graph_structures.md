# CS and programming knowledge as graphs and skill models (notes for the Anneal course-graph format)

Reading guide. Each finding is tagged with how it was verified:

- **[primary]** = I read the primary document itself in this session.
- **[secondary]** = taken from another paper's or page's description of the source.
- **[snippet]** = seen only in a search-result summary; treat as a lead to re-check, not as a settled fact.

Each finding is also marked **(empirical)** or **(consensus)** = curriculum-committee or maintainer judgement, where that distinction matters.

Anneal terms used below: *component node* (one memory atom, several equivalent questions), `requires` (boolean AND prerequisite edge), `practice` (weighted edge: practising B counts as fraction f of a review of A).

---

## 1. ACM/IEEE/AAAI curricula (CS2013, CS2023), CSTA K-12, AP

### Takeaway
CS2013 and CS2023 are four-level containment hierarchies (knowledge area > knowledge unit > topic, plus learning outcomes) with hours and a skill level attached. They are not prerequisite graphs: CS2023 says explicitly that topic numbering implies no order or dependency, and expresses cross-links only as "See also" annotations, per-area maths requirements, and one coarse rule ("Software competency is a prerequisite for most other competency areas"). All of it is committee consensus, not empirical structure.

### Cited Findings

**CS2023 knowledge model**

- Formal structure, verbatim: "Knowledge model = { Knowledge areas }", "Knowledge area = { Knowledge units }", "Knowledge unit = { Topics } + { Learning outcomes }"; in CS2023 a knowledge area is extended to "{ Knowledge units } + { Professional dispositions }". [primary] (consensus) — [CS2023 §1.3 Introduction to Knowledge Model](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- 17 knowledge areas: AI, AL (Algorithmic Foundations), AR, DM, FPL, GIT, HCI, MSF (Mathematical and Statistical Foundations), NC, OS, PDC, SDF (Software Development Fundamentals), SE, SEC, SEP, SF, SPD. [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- Topic tiers: "Topic ∈ { CS Core } ∪ { KA Core } ∪ { Non-core }". CS Core topics are those "every computer science graduate must know"; KA Core topics are "recommended for more in-depth study". The "sunflower model" replaces CS2013's Tier-1/Tier-2: all programmes cover CS Core, and choose which areas' KA Core to cover in depth. [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- Hours: CS Core is estimated at 270 instructional hours in total. "Instructional hours are hours spent in the classroom imparting knowledge regardless of the pedagogy used." A course is assumed to be about 40 instructional hours. [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- CS Core / KA Core hours per area (Table 2 of the document): AI 12/18; AL 32/32; AR 9/16; DM 10/26; FPL 21/19; GIT 4/70; HCI 8/16; MSF 55/145; NC 7/24; OS 8/13; PDC 9/26; SDF 43/–; SE 6/21; SEC 6/35; SEP 18/14; SF 18/8; SPD 4/–. Total CS Core 270; KA Core total "N/A" (KA Core subsets are not additive). [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- "Over 50% of the knowledge units in the 17 knowledge areas of CS2023 include CS Core topics and over 75% of the knowledge units include KA Core topics." [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- Skill levels: four, "Explain, Apply, Evaluate, and Develop", "loosely aligned with the revised Bloom's taxonomy". "Explain is the prerequisite skill for the other three levels." Mapping: Explain = Remember + Understand; Apply = Apply (+ part of Analyze); Evaluate = Analyze + Evaluate; Develop = Create. Each level has a verb list (e.g. Apply includes "debug", "predict", "trace", "test"; Develop includes "compose", "design", "refactor", "write"; Evaluate includes "compare", "choose", "defend"). [primary] (consensus) — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- Skill levels are attached to *topics*, not to learning outcomes, and are "recommended, not prescriptive". Learning outcomes lost their per-outcome skill labels and were renamed "Illustrative Learning Outcomes" because "additional learning outcomes can be specified at other skill levels for each topic". [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- Dependencies: topics are numbered `<KA>-<KU>: Decimal.alphabetic.roman` (e.g. `AI-Search: 3.c.i`), but "The enumeration should not be construed as implying any order or dependency among the topics." Cross-area relationships are marked only with "See also:" annotations. Some areas are "primary repositories" for topics referenced elsewhere (SDF for all introductory programming, AL for all algorithms, MSF, SEP). [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- The only stated prerequisite rules at curriculum level: sequence courses by (a) "Mathematics requirements listed for the courses" and (b) "Software competency is a prerequisite for most other competency areas." MSF topics are designated KA Core "to indicate that they are required for KA Core topics in other knowledge areas". Each knowledge area lists maths requirements as "required" or "desirable". [primary] (consensus) — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- Three representative competency areas, each a subset of knowledge areas: Software (SDF, AL, FPL, SE), Systems (SF, AR, OS, PDC, NC, SEC, DM), Applications (GIT, AI, SPD, HCI, SEC, DM); SEP and MSF belong to all. [primary] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)

**CS2023 competency model**

- CS2023 treats competency "as a point in a 3D space with knowledge, skills, and dispositions as the three axes". Earlier definitions: IT2017 "Competency = Knowledge + Skills + Dispositions in context"; CC2020 "Competency = Knowledge ∩ Skills ∩ Dispositions". [primary] — [CS2023 §1.4 Introduction to Competency Framework](https://csed.acm.org/wp-content/uploads/2024/04/1.4-Introduction-to-Competency-Framework.pdf)
- Specification format: "Competency Specification = Task + Competency Statement + Knowledge + Skills + Dispositions". Fields: **Task**; **Competency statement**; **Required knowledge** ("List of knowledge area-knowledge unit pairs needed to complete the task"); **Required skills** (Explain / Apply / Evaluate / Develop); **Desirable professional dispositions** (Adaptable / Collaborative / Inventive / Meticulous / Persistent / Proactive / Responsive / Self-Directed / Other). [primary] — [CS2023 §1.4](https://csed.acm.org/wp-content/uploads/2024/04/1.4-Introduction-to-Competency-Framework.pdf)
- CS2023 offers a *framework*, not a full model: "a comprehensive enumeration of tasks [is] intractable". Atomic tasks are points in a component × activity × constraint space (e.g. "Evaluate the efficiency of a parallel algorithm"); "most competency specifications will be written for compound tasks created by combining two or more atomic tasks". [primary] — [CS2023 §1.4](https://csed.acm.org/wp-content/uploads/2024/04/1.4-Introduction-to-Competency-Framework.pdf)
- The design algorithm includes the step "Include additional knowledge units that are prerequisites for the knowledge units listed in the aggregation" — so unit-level prerequisites are assumed to exist, but the framework document gives no machine-readable list of them. [primary] — [CS2023 §1.4](https://csed.acm.org/wp-content/uploads/2024/04/1.4-Introduction-to-Competency-Framework.pdf)

**CS2013 (as described in the CS2023 report)**

- CS2013 had 18 knowledge areas (CS2023 dropped Computational Science and renamed nine). Core: Tier 1 = 165 hours, Tier 2 = 143 hours (308 total; CC2001 had 280, CS2008 290). Programmes were expected to cover 100% of Tier 1 and at least 80% of Tier 2. [primary, via CS2023] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- CS2013 mastery levels were on learning outcomes: "Familiarity ('What do you know about this?'), Usage ('What do you know how to do?') and Assessment ('Why would you do that?')". CS2023 renamed Familiarity → Explain, Assessment → Evaluate, and split Usage into Apply and Develop. [primary, via CS2023] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- CS2013 Tier-1/Tier-2 hours for the areas closest to programming: SDF 43/0; Discrete Structures 37/4; Algorithms and Complexity 19/9; Programming Languages 8/20; Systems Fundamentals 18/9. [primary, via CS2023 Table 2] — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)

**CSTA K-12 standards**

- The 2017 CSTA standards are built from the K-12 CS Framework: five core concepts (17 subconcepts) and seven practices. Standards are identified as Level–Concept–Number, with concept codes AP (Algorithms and Programming), CS, DA, IC, NI. Grade bands: 1A (ages 5-7), 1B (8-11), 2 (11-14), 3A (14-16), 3B (16-18, for students going beyond the requirement for all). The standards are described as "coherent and vertically aligned". [snippet] (consensus) — [CSTA standards page](https://csteachers.org/k12standards/standards/); [2017 progression chart](https://csteachers.org/wp-content/uploads/2025/03/2017-csta-k-12-standards-progression-chart.pdf)

### Inferences
- The ACM curricula are a *taxonomy with weights* (hours, tier, skill level), not a dependency graph. They are useful to Anneal as a tagging vocabulary and a coverage checklist (e.g. tag a node `SDF-Fundamentals`), not as a source of `requires` edges.
- CS2023's choice to attach a skill level to a topic, and to allow several outcomes at different levels per topic, maps onto a two-dimensional node identity: *(topic, skill level)*. A single topic such as "binary search" legitimately produces separate atoms for explain, apply (trace), evaluate (choose/compare) and develop (write). "Explain is the prerequisite skill for the other three levels" is the committee's one stated intra-topic ordering.
- CSTA's structure is a *strand × grade-band grid*: the progression is "same strand, next band", which is a chain per subconcept rather than a general DAG.
- The CS2023 competency specification is a compound-task node whose "Required knowledge" is an AND-list of knowledge units — structurally the same as an Anneal node with several `requires` edges, but at far coarser grain.

### Gaps
- I did not open the CS2013 final report itself; counts of CS2013 knowledge units and learning outcomes are not verified here. A copy is at [algs4.cs.princeton.edu](https://algs4.cs.princeton.edu/home/CS2013-final-report.pdf).
- Total number of CS2023 knowledge units, and the per-unit "Table of Core Topics" with skill levels, were not extracted (they are in Section 3 of the [full report](https://csed.acm.org/wp-content/uploads/2024/05/The-Report.pdf)).
- Total number of CSTA standards, and the per-band counts, not found. The CSTA standards have been under revision since 2017; I did not verify the current status of a newer edition.
- AP CS A / AP CS Principles frameworks (units, learning objectives, essential-knowledge statements): no source retrieved in this session.

---

## 2. Concept-level prerequisite graphs in CS: datasets, agreement, accuracy

### Takeaway
Human experts agree only moderately on what a concept prerequisite is: reported kappas are about 0.6-0.7 with a binary label, and 0.3 with a three-way "somewhat a prerequisite" label. Automatic mining reaches F1 of roughly 0.70-0.76 on these datasets. Both numbers argue against treating any single mined or hand-drawn prerequisite edge as ground truth.

### Cited Findings

**Pan et al., ACL 2017 (MOOC concept prerequisites)**

- Three Coursera datasets. ML: 5 courses, 548 videos, 244 concepts, 5,676 negative / 1,735 positive pairs, κ = 0.63. DSA (data structures and algorithms): 8 courses, 449 videos, 201 concepts, 3,877 / 1,148 pairs, κ = 0.65. CAL (calculus): 7 courses, 359 videos, 128 concepts, 1,411 / 621 pairs, κ = 0.59. [primary] (empirical) — [Pan et al. 2017](https://keg.cs.tsinghua.edu.cn/jietang/publications/ACL17-Pan-et-al-Prerequisite-Relationship-MOOCs.pdf)
- Annotation: a random 25% of all concept pairs per dataset; "three human annotators majoring in the corresponding domain" labelled each pair as "a is b's prerequisite", "b is a's prerequisite" or "no prerequisite relationship"; majority vote; κ is the average of pairwise kappas. [primary] — [Pan et al. 2017](https://keg.cs.tsinghua.edu.cn/jietang/publications/ACL17-Pan-et-al-Prerequisite-Relationship-MOOCs.pdf)
- Best classifier (random forest on seven semantic/contextual/structural features): F1 = 72.6 (ML), 72.5 (DSA), 71.1 (CAL). The paper reports improvements of "+5.9-48.0% by F1-score" over baselines. [primary] — [Pan et al. 2017](https://keg.cs.tsinghua.edu.cn/jietang/publications/ACL17-Pan-et-al-Prerequisite-Relationship-MOOCs.pdf)
- One feature idea worth noting: asymmetry of mention — "In videos where concept A is taught, if the teacher also mentions concept B for a lot but not vice versa, then B is more likely to be a prerequisite of A." [primary] — [Pan et al. 2017](https://keg.cs.tsinghua.edu.cn/jietang/publications/ACL17-Pan-et-al-Prerequisite-Relationship-MOOCs.pdf)

**LectureBank (Li et al., AAAI 2019)**

- Corpus: 60 courses, 1,352 lecture files, 51,939 slides across NLP (35 courses), ML (12), AI (5), DL (4), IR (4). [primary] — [Li et al. 2019](https://arxiv.org/pdf/1811.12181)
- Prerequisite graph: 208 concepts (from Fabbri et al. 2018), every pair annotated by two NLP PhD students, Cohen's κ = 0.7. The intersection of the two annotators gives 921 edges; the experiments use "921 positive concept pairs and 41,829" negatives, so about 2% of ordered pairs are edges. 12 pairs formed two-node cycles. [primary] (empirical) — [Li et al. 2019](https://arxiv.org/pdf/1811.12181)
- Edge definition given to annotators: "is A a prerequisite of B; i.e., do you think learning the concept A will help one to learn the concept B?" Long-range dependencies count: "if one topic is typically learned before the other in a university course and is helpful in building up knowledge for learning another concept, we considered this earlier concept a prerequisite". The authors concede "the criteria may be subjective". [primary] — [Li et al. 2019](https://arxiv.org/pdf/1811.12181)
- With a ternary label ("not a prerequisite, somewhat a prerequisite or a true prerequisite") on the same pairs, Fabbri et al. 2018 reported κ = 0.3. LectureBank merged "somewhat" into "prerequisite" and noted that transitive ("long") dependencies are a source of annotator confusion. [primary, citing Fabbri] — [Li et al. 2019](https://arxiv.org/pdf/1811.12181)
- Best prediction on LectureBank: SVM, precision 0.835, recall 0.668, F1 0.740; on TutorialBank, SVM F1 0.761. Graph autoencoders trade precision for recall (VGAE on LectureBank: P 0.545, R 0.921, F1 0.684). [primary] — [Li et al. 2019](https://arxiv.org/pdf/1811.12181)
- LectureBank 2.0 expanded to 322 concepts; all-pairs annotation by two graduate annotators in new domains gave κ = 0.6396 (computer vision) and 0.8038 (bioinformatics). [snippet] — [Li et al. 2021, cross-domain prerequisite chains](https://arxiv.org/pdf/2105.03505)

**Other datasets**

- University Course Dataset (Liang et al.): 654 courses from US universities, 861 course-level prerequisite edges, 1,008 annotated concept pairs over 406 unique concepts. [snippet] — [Roy et al. 2018, Inferring Concept Prerequisite Relations from Online Educational Resources](https://arxiv.org/pdf/1811.12640)
- RefD (Liang et al. 2015) is a Wikipedia "reference distance" measure used as a baseline feature in Pan et al. [primary for its use as a baseline only] — [Pan et al. 2017](https://keg.cs.tsinghua.edu.cn/jietang/publications/ACL17-Pan-et-al-Prerequisite-Relationship-MOOCs.pdf)
- MOOCCube (Yu et al., ACL 2020): "over 700 MOOC courses, 38k videos, 200k students, and 100k concepts with 300k relation instances" (all relation types). A later derived subset reports 683 courses, 25,161 concepts and 1,027 prerequisite relationships. [snippet] — [MOOCCube paper](https://aclanthology.org/2020.acl-main.285); [derived-subset figures](https://arxiv.org/pdf/2506.22303)
- MOOCCubeX: 4,216 courses, 230,263 videos, 358,265 exercises, 637,572 fine-grained concepts. [snippet] — [MOOCCubeX repository](https://github.com/THU-KEG/MOOCCubeX)

### Inferences
- A binary "is A a prerequisite of B" question at κ ≈ 0.6-0.7 means two competent experts will disagree on a substantial minority of candidate edges. The annotators' working definition ("will help one to learn") is also much weaker than Anneal's `requires` ("cannot be learned without"). Anneal's hard AND edge should be reserved for the strict subset — where the later node's question literally cannot be answered without the earlier atom — and the softer "helps" relation should be something else (ordering hint, or nothing).
- The drop from κ 0.7 to 0.3 when a "somewhat" category is added shows that edge *strength* is not something authors can label reliably by intuition. This is relevant to Anneal's weighted `practice` edges: author-assigned fractions are likely to be noisy, so a small set of discrete values (or values estimated from response data) is more defensible than fine-grained hand-tuned weights.
- Annotators stumbled on transitivity. A format should state explicitly whether `requires` is stored as a transitive reduction (direct edges only) — otherwise authors will disagree about whether to list ancestors.
- Edge density of about 2% of ordered pairs (921 of ~42,750) on a 208-concept graph gives an average of about 4.4 prerequisites per concept under the loose "helps" definition; a strict definition would be sparser.
- Mined graphs at F1 ≈ 0.7 are usable as *suggestions* to an author, not as an authoritative course graph.

### Gaps
- AL-CPL (Liang et al. 2018) and CrowdComp: no figures retrieved.
- The official MOOCCube prerequisite-pair count and its annotation agreement were not retrieved; only headline totals and a third-party subset.
- None of these datasets is at the grain of programming atoms ("for loop", "off-by-one in range"). They are at lecture-topic grain ("Hidden Markov Models", "backpropagation"). I found no public, human-annotated prerequisite graph at CS1 atom grain.
- I did not find a study measuring agreement between *instructors* (rather than graduate annotators) on CS concept prerequisites.

---

## 3. Course-level prerequisite structures in CS degree programmes

### Takeaway
Curricular Analytics treats a degree as a course DAG and measures it (delay factor, blocking factor, cruciality, total complexity); higher complexity is associated with lower graduation rates. On whether formal prerequisites are actually *necessary*, what I found is correlational only: prerequisite grades predict later grades, which does not show the prerequisite is required.

### Cited Findings
- Heileman's metrics: blocking factor = "the number of courses that a student is prevented from taking until a specific course is passed"; delay factor = "the longest chain of prerequisites that passes through a course"; cruciality = blocking + delay; curricular complexity = sum of cruciality over all courses. [snippet of package documentation] — [CurricularAnalytics R vignette](https://cran.r-project.org/web/packages/CurricularAnalytics/vignettes/CurricularAnalytics.html)
- Studies using the framework report that as curricular complexity increases, graduation rates decrease (single-institution analyses at Utah State and UNM). [snippet] (empirical, observational) — [Utah State honors thesis](https://digitalcommons.usu.edu/cgi/viewcontent.cgi?article=1945&context=honors); [UNM thesis](https://digitalrepository.unm.edu/cgi/viewcontent.cgi?article=1288&context=ece_etds)
- A SIGCSE 2019 study of an upper-division advanced data structures course found "a strong correlation between prerequisite proficiency and final exam performance". [snippet] (empirical, correlational) — [SIGCSE 2019 paper](https://dl.acm.org/doi/pdf/10.1145/3287324.3287419)
- A study of a machine learning course found prerequisite course grades "fairly predictive of both exam and course grades, though to different extents". [snippet] (empirical, correlational) — [Prerequisites and Performance in a Machine Learning Course](https://dl.acm.org/doi/10.1145/3769994.3770020)
- CS2023 itself frames maths prerequisites as something that can be relaxed: listing maths requirements per knowledge area "provides for the possibility of covering the mathematics required for a computer science course within the course instead of as a prerequisite gatekeeper mathematics course". [primary] (consensus) — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)

### Inferences
- Course-level prerequisites are a blunt instrument: a whole-course edge stands in for a handful of specific concept dependencies. CS2023's "cover the maths within the course" stance is the committee acknowledging this. For Anneal this supports atom-level `requires` edges over module-level ones, and supports letting a course pull in a few prerequisite atoms from another course rather than the whole course.
- Delay factor and blocking factor are directly computable on an Anneal graph and are useful authoring diagnostics: a node with a very high blocking factor is a single point of failure for the learner's progress; a very long `requires` chain delays first contact with motivating material.

### Gaps
- I found no causal (e.g. regression-discontinuity or natural-experiment) study of whether enforcing a CS prerequisite improves outcomes. The search surfaced only correlational work. This is a real gap in what I could find, not evidence that such studies do not exist.
- I did not read the Heileman et al. primary papers; the metric definitions above come from the R package documentation summary. Primary source to check: [curricularanalytics.org](https://curricularanalytics.org).
- No CS-specific numbers (typical delay factor or complexity of CS degrees) retrieved.

---

## 4. Programming skill models: hierarchy, knowledge components, misconceptions

### Takeaway
There is consistent evidence that tracing, explaining and writing code are distinct but related skills, and that tracing comes early. The exact hierarchy is not settled: the original evidence is correlational on 30-40 students, and a 600+ student replication found several equally good structural models, with the original not among the best. For knowledge components, syntax-level (AST node) KCs do produce learning curves — but only when learners get many small problems.

### Cited Findings

**Tracing / explaining / writing**

- Lopez et al. (ICER 2008) used stepwise regression on one end-of-semester exam to build a hierarchical path diagram with code writing at the top, "basic" and "data" questions at the bottom, and "explain" and iterative-tracing ("tracing2") questions in between. Tracing iterative code alone explained 15% of the variance in writing (R² = 0.15), explain questions alone 7%, but "in combination" the two accounted for 46% (R² = 0.46). [secondary: as reported by Venables et al.] (empirical) — [Venables, Tan & Lister 2009](https://opus.lib.uts.edu.au/bitstream/10453/11384/1/2009002706OK.pdf)
- The BRACElet hierarchy as stated by Venables et al.: knowledge of basic constructs at the bottom, tracing and then explaining as intermediate skills, "At the top of the hierarchy is the ability to write code." Earlier BRACElet work found "students who could trace code with less than 50% accuracy could not usually explain similar code". [primary for the description] — [Venables, Tan & Lister 2009](https://opus.lib.uts.edu.au/bitstream/10453/11384/1/2009002706OK.pdf)
- Venables et al.'s replication (32 students, their own exam) was "broadly consistent" with Lopez but found the explain–write relationship "particularly sensitive to the specific questions asked". Explanation vs writing: R² = 0.49 across all students, but only 0.06 among students who did not get full marks on explanation. Two iterative *writing* tasks predicted each other at R² = 0.8, which the authors treat as "an informal upper expectation" for any non-writing predictor. Lopez's own two writing questions had class averages of 29% and 45%. [primary] (empirical) — [Venables, Tan & Lister 2009](https://opus.lib.uts.edu.au/bitstream/10453/11384/1/2009002706OK.pdf)
- Fowler et al. 2022 replicated Lopez with structural equation modelling on 600+ students (vs. 38 in the original) in a non-major Python course. They "found multiple best-fitting structural models"; the original hierarchy "did not appear among the 'best' candidates, but similar models did". They argue that performance at one moment in time "is not sufficient to determine teaching order". [snippet of abstract] (empirical) — [Fowler et al. 2022, Computer Science Education 32(3)](https://par.nsf.gov/biblio/10340072)
- Pradhan Newar, Fowler, Smith & Poulsen (2024) used association-rule "conviction" on four exams (611-677 students each) over five skills (write, trace, reverse trace, sequence/Parsons, explain). Tracing appeared to be a prerequisite for writing, explaining and sequencing at both thresholds tested. Writing-before-explaining held only under one threshold (p = 1.27×10⁻³ at the mean; p = 0.72 at the median). Sequencing (Parsons) showed no clear prerequisite relation with writing or explaining. The authors conclude writing is "not clearly a terminal skill". [primary, via summary of full text] (empirical) — [arXiv:2410.12967](https://ar5iv.labs.arxiv.org/html/2410.12967)
- Xie et al. 2019 propose four sequenced skills: tracing (reading semantics), writing correct syntax, comprehending templates (reading), and writing code with templates. In an exploratory mixed-methods comparison with a traditional curriculum, incremental skill teaching "resulted in improved completion rate on practice exercises, and decreased error rate and improved understanding of the post-test". [snippet of abstract] (theory + small exploratory study) — [Xie et al. 2019](https://faculty.washington.edu/ajko/papers/Xie2019IntroCSTheoryOfInstruction.pdf)
- Denny, Luxton-Reilly & Simon (ICER 2008) found Parsons-problem exam scores correlated notably with code-writing scores, with low correlation between writing and tracing and between Parsons and tracing. They argue Parsons marks show what students do not know "much less ambiguously" than writing marks. [snippet] (empirical) — [Denny et al. 2008 (DOI 10.1145/1404520.1404532)](https://unpaywall.org/10.1145%2F1404520.1404532); summarised in [Micro Parsons exam study](https://arxiv.org/html/2405.19460v1)

**Knowledge-component models**

- Rivers, Harpstead & Koedinger (ICER 2016) used AST node types as KCs on 89 students and 40 problems. Their combined learning curve *rose* (error 29.7 → 40.6), and only 5 of 48 KCs (about 10%) showed satisfactory learning. [secondary: as reported in the 2024 replication] (empirical) — [Demirtaş, Fowler & Cunningham, EDM 2024](https://educationaldatamining.org/EDM2024/proceedings/2024.EDM-long-papers.5/index.html)
- The EDM 2024 replication: seven semesters, 400-700 students each, 129 unique questions plus 80 isomorphic variants, AFM in DataShop. AST-KC model beat single-KC and random-KC baselines (mean AIC 543,478 vs 581,475 and 579,878; student-stratified RMSE 0.458 vs 0.476 and 0.472). Combined error fell 13-24 percentage points every semester. About 45.6% (SD 6.2%) of KCs showed satisfactory learning; 22 of 39 well-sampled KCs did so in every semester. Instructor solutions averaged 14.44 KCs per problem. [primary, via summary] (empirical) — [EDM 2024](https://educationaldatamining.org/EDM2024/proceedings/2024.EDM-long-papers.5/index.html)
- Which KCs worked: control flow nodes (For, If, Return) learned consistently; Dict/Tuple/List showed learning with few opportunities, which the authors attribute to those nodes measuring "only declaration"; operators were inconsistent (BoolOp good, UnaryOp/Not poor). [primary, via summary] — [EDM 2024](https://educationaldatamining.org/EDM2024/proceedings/2024.EDM-long-papers.5/index.html)
- Dose matters more than sample size: KCs with good curves had median 68 and 64 practice problems, versus 30 for "no learning" KCs; results with 40 students matched those with 400. Conclusion: "a large number of small programming problems may be necessary to support learning curve analysis in introductory programming", with isomorphic questions suggested as the way to make them. [primary, via summary] — [EDM 2024](https://educationaldatamining.org/EDM2024/proceedings/2024.EDM-long-papers.5/index.html)
- The model fit improvement from AST KCs over a single KC is real but small (RMSE 0.458 vs 0.476). [primary, via summary] — [EDM 2024](https://educationaldatamining.org/EDM2024/proceedings/2024.EDM-long-papers.5/index.html)
- KC-Finder (Shi, Schmucker, Chi, Barnes & Price, EDM 2023) discovers KCs from student code with a neural model that predicts submission correctness and builds learning-curve theory into the architecture. [snippet] — [KC-Finder](https://files.eric.ed.gov/fulltext/ED630850.pdf)
- CSEDM data challenge / CodeWorkout dataset: Java CS1, Spring 2019, 246 students, 50 open-ended problems, about 46,825 submissions; one source reports 18 human-written KC tags in total. Most problems ship without test cases. [snippet] — [Open-ended knowledge tracing](https://arxiv.org/html/2203.03716v3); [KC-level labelling paper](https://arxiv.org/html/2602.17542v2)
- A 2025 follow-up extracts *pattern-based* KCs (recurring code structures) rather than single AST nodes from student code. [snippet] — [Pattern-based KC extraction](https://arxiv.org/html/2508.09281)

**Misconceptions, notional machines, concept inventories**

- Sorva's catalogue of 162 novice misconceptions is described as one of the two largest collections of programming misconceptions. [snippet] — [A Curated Inventory of Programming Language Misconceptions](https://www.researchgate.net/publication/352770037_A_Curated_Inventory_of_Programming_Language_Misconceptions)
- A notional machine "is an idealized abstraction" of the computer as executor of programs in a language, and is distinct from the student's mental model of it; many misconceptions are attributed to an inaccurate understanding of the notional machine. [snippet] (theory) — [Sorva 2013, Notional Machines and Introductory Programming Education](https://dl.acm.org/doi/pdf/10.1145/2483710.2483713)
- SCS1 is a multiple-choice CS1 assessment in pseudocode, built as an isomorphic replication of the FCS1 and validated with classical test theory; Xie et al. 2019 re-examined it with item response theory because CTT could not separate question properties from learner knowledge. Guzdial argues "language independent" is the wrong label — these are "multi-lingual pseudocode-based assessments". [snippet] — [SCS1 replication paper](https://www.springerprofessional.de/doi/10.1145/2960310.2960316); [Xie et al. IRT evaluation](https://faculty.washington.edu/ajko/papers/Xie2019IRTEvaluation.pdf); [Guzdial, CACM blog](https://cacm.acm.org/blogcacm/we-should-stop-saying-language-independent-we-dont-know-how-to-do-that)
- BDSI is described as a concept inventory for basic data structures with a validity argument. [snippet] — [Assessing How Pre-requisite Skills Affect Learning of Advanced Concepts](https://www.researchgate.net/publication/341872471_Assessing_How_Pre-requisite_Skills_Affect_Learning_of_Advanced_Concepts)

### Inferences
- The defensible reading of the hierarchy literature is: (1) tracing, explaining, Parsons and writing are *separately measurable* skills on the same content; (2) tracing is the best-supported precursor; (3) the order among explain / Parsons / write is unstable across studies and question sets. For Anneal: model these as *different nodes (or question modes) over the same concept*, put a `requires` edge only from trace to the others, and do not hard-code explain → write.
- The Lopez R² pattern (15% and 7% alone, 46% together) is what an AND-style dependency looks like in data: neither skill alone predicts writing, both together do. That is mild support for conjunctive `requires` semantics on write-level nodes.
- Venables' writing-vs-writing R² of 0.8, and Lopez's two writing questions averaging 29% and 45%, show that two "equivalent" code-writing questions are not interchangeable in the way two arithmetic variants are. Anneal's assumption that a component's questions are equivalent needs the questions to be *isomorphic* (same structure, different surface), not merely on the same topic.
- AST-node KCs working only with dozens of opportunities per KC is the programming-specific argument for Anneal's design of many small questions per atom, and for `practice` edges: a typical small problem touches about 14 syntax-level KCs, so each write-level question is implicitly a review of many earlier atoms.
- The KC that "learned easily" because it only measured *declaration* (Dict/List/Tuple) is a warning about node definition: "can declare a dict" and "can choose and use a dict to solve a problem" are different atoms that an AST-node model conflates.
- Misconception catalogues and concept-inventory distractors are a ready source of multiple-choice distractors and of "predict the output" items targeted at specific notional-machine errors (aliasing, parameter passing, loop bounds).

### Gaps
- Lopez et al. 2008 primary text not read; numbers are via Venables 2009. A third-party summary page gave different figures (tracing–writing correlation about 0.63, 39% of variance) — [Academia.edu summary](https://www.academia.edu/14726691/Relationships_between_reading_tracing_and_writing_skills_in_introductory_programming) — which conflicts with the 15%/46% reported by Venables; the two may refer to different analyses (raw correlation vs path-model step). Needs checking against the original (DOI 10.1145/1404520.1404531).
- Fowler et al. 2022 fit statistics and Denny et al. 2008 correlation coefficients not retrieved.
- SCS1 item count and topic list, BDSI item count, and the "Foundations of CS" concept inventory: not verified in this session.
- PFA/AFM comparisons on programming data beyond the EDM 2024 paper, and Shi et al.'s quantitative results, were not read.
- Sorva's catalogue itself (in his 2012 thesis) was not opened; the 162 figure is second-hand.

---

## 5. How existing programming-practice systems structure content and review

### Takeaway
Exercism is the most explicit public schema: concepts are nodes; *concept exercises* teach concepts and are gated by an AND-list of prerequisite concepts; *practice exercises* carry a separate `practices` list — an untyped, unweighted version of Anneal's `practice` edge. Execute Program is the closest product to Anneal (lesson graph + spaced repetition, every prompt answered by running code), but its scheduler is not publicly documented.

### Cited Findings

**Exercism (track `config.json`, version 3)**

- Concept exercise fields: `uuid`, `slug`, `name`, `concepts` — "an array of concept slugs that are taught by this concept exercise"; `prerequisites` — "an array of concept slugs that must be unlocked before a student can start this exercise"; optional `status` (`wip`, `beta`, `active`, `deprecated`). [primary] — [Exercism config.json docs](https://exercism.org/docs/building/tracks/config-json)
- Practice exercise fields: `uuid`, `slug`, `name`, `practices` — "an array of concept slugs that the exercise is helping students practice"; `prerequisites` (same meaning); `difficulty` 1-10 (1-3 easy, 4-7 medium, 8-10 hard); optional `status`. [primary] — [Exercism config.json docs](https://exercism.org/docs/building/tracks/config-json)
- Top-level `concepts` array entries: `uuid`, `slug`, `name` (and optional `tags`). `wip` exercises are "not ... used for unlocking logic". Example entry in the docs: `"concepts": ["if-statements", "numbers"]`, `"prerequisites": ["basics"]`. [primary] — [Exercism config.json docs](https://exercism.org/docs/building/tracks/config-json); [concept exercises docs](https://exercism.org/docs/building/tracks/concept-exercises)
- Guidance on `practices`: list concepts "that this Practice Exercise actively allows a student to practice"; "Try and choose 3 - 8 Exercises that practice each Concept"; "at least two Exercises that allow someone to practice the basics of a Concept". [primary] (maintainer consensus) — [Exercism practice exercises docs](https://exercism.org/docs/building/tracks/practice-exercises)
- Guidance on `prerequisites` for practice exercises: "all Concepts that a student needs to have covered to be able to complete the exercise" in at least one idiomatic way; when several approaches exist, "the maintainer should choose the one approach that they would like to unlock the Exercise". [primary] — [Exercism practice exercises docs](https://exercism.org/docs/building/tracks/practice-exercises)
- Granularity and shape: "Exercises are structured as a tree with an introductory exercise at the top"; each concept exercise "is extremely focused, and ideally teaches only one concept"; "a small and highly-targeted step". The tree "should represent the concepts that exist in this specific language" — e.g. Go has no enums, so its tree introduces constants instead. Teams should implement "the first five or six concepts first". [primary] (maintainer consensus) — [Exercism syllabus docs](https://exercism.org/docs/building/tracks/syllabus)
- Concept exercises "should be named after their story/theme, not after their concept(s)"; each concept has its own `introduction.md`. [primary] — [Exercism concept exercises docs](https://exercism.org/docs/building/tracks/concept-exercises)
- Exercism has no review scheduling in this schema: unlocking is one-time and prerequisite-based. [primary: absence in the documented schema] — [Exercism config.json docs](https://exercism.org/docs/building/tracks/config-json)

**Execute Program**

- Each course is described by the company as a graph of lessons; the founder has said it has run "a knowledge graph plus spaced repetition system since 2019". [snippet] — [Execute Program](https://www.executeprogram.com/); [HN comment by the founder](https://news.ycombinator.com/item?id=35517841)
- Andy Matuschak's observations: "lessons don't unlock until you've successfully reviewed their prerequisites"; "Readers answer Execute Program's prompts by executing a program"; "Execute Program doesn't have non-executable prompts"; prompts "act both as application prompts and recall prompts"; lessons "are quite short"; several examples can share a code "preamble"; "Missed answers in Execute Program's reviews don't penalize the student unless they 'give up'"; progress mechanics "emphasize completing new lessons over increasing recall duration". [primary: third-party observer's notes] — [Matuschak notes on Execute Program](https://notes.andymatuschak.org/zSsjk5UvNPGrYp8B6DEFCMS)
- A user account describes expanding review intervals with a reset to the start of the interval sequence on failure. [snippet, secondary] — [mike.place, 2020](https://mike.place/2020/executeprogram/)

**Others**

- Math Academy (maths, but the nearest published design to Anneal's `practice` edges) notes that prerequisite topics are not always implicitly practised by later topics, so "repetitions cannot simply trickle down to prerequisite topics" — hence explicit, weighted "encompassing" relations in its FIRe scheme. [snippet] — [Math Academy, How Our AI Works](https://www.mathacademy.com/how-our-ai-works); [Skycak on FIRe](https://www.justinmath.com/individualized-spaced-repetition-in-hierarchical-knowledge-structures/)
- Hyperskill (JetBrains Academy): a "knowledge map" of topics grouped by domain and "connected by prerequisites"; each topic page lists required and dependent topics; topics are theory + practice units and projects apply them in bulk. Repetition is a daily "Problem of the Day" drawn from completed topics, not a documented spaced-repetition schedule. [snippet] — [Hyperskill knowledge map help](https://support.hyperskill.org/hc/en-us/articles/4406586984468-Knowledge-map-and-what-it-is-for); [JetBrains blog 2019](https://blog.jetbrains.com/blog/2019/07/09/whats-new-in-jetbrains-academy-more-java-projects-and-topics-computer-science-essentials-and-problem-of-the-day/)
- PrairieLearn: a question is `question.html` plus `server.py`, which generates each variant's random parameters and correct answers from a variant seed; homeworks are "formative assessments designed for mastery learning" with unlimited retries on fresh variants; code questions use external graders or full "workspaces", which can themselves be randomised. [snippet of official docs] — [PrairieLearn server.py docs](https://docs.prairielearn.com/question/server/); [PrairieLearn concepts](https://prairielearn.readthedocs.io/en/latest/concepts); [workspaces docs](https://github.com/PrairieLearn/PrairieLearn/blob/master/docs/workspaces/index.md)

### Inferences
- Exercism separates three relations that Anneal currently folds into two edge types: *teaches* (exercise → concept), *prerequisites* (concept AND-list gating an exercise), and *practices* (exercise → concepts it exercises). Exercism's `practices` is exactly Anneal's `practice` edge with f omitted. The Exercism rule "3-8 exercises per concept, at least two basic" is a workable authoring target for the number of practice sources per atom.
- Exercism's guidance that a practice exercise solvable several ways should list the prerequisites of *one chosen idiomatic approach* is a practical answer to the OR-prerequisite problem under AND-only semantics: the author picks one path. The cost is that a learner who knows a different sufficient set is still gated.
- Exercism's concepts are language-specific ("the concepts that exist in this specific language"). A CS course graph therefore needs two layers if it is to be reused: language-independent concept nodes (iteration, accumulation) and language-binding nodes (Python `for … in range`).
- Execute Program demonstrates that "every prompt is an executable example whose output the learner types" is sufficient for an entire commercial course catalogue. In Anneal terms that is the *exact text answer* type with a code runner producing the expected answer — the cheapest path to a CS-capable format.
- Execute Program gates new lessons on *successful review* of prerequisites, not just on first completion — a stricter `requires` than Exercism's one-time unlock, and closer to what a spaced-repetition tutor wants.

### Gaps
- Execute Program's interval lengths and whether reviews of a later lesson credit earlier lessons are not publicly documented, as far as I could find. The company FAQ page returned no content, and the founder's HN comment could not be fetched in full.
- Exercism's separate "Concepts" docs page and any formal statement of unlock semantics (e.g. whether completing a concept exercise marks all its `concepts` as learned) were not read.
- Codecademy, roadmap.sh, freeCodeCamp, Runestone and CodingBat: not researched in this session. (From general knowledge only, unverified: freeCodeCamp and CodingBat are linear lists of challenges with unit-test checks; roadmap.sh publishes hand-drawn roadmap graphs.)

---

## 6. Question types that suit programming

### Takeaway
The validated item formats for programming are: output prediction / tracing, explain-in-plain-English, Parsons problems, and code writing graded by tests — each measuring a partly distinct skill. Parameterised generation (PrairieLearn-style) is the standard way to get many isomorphic variants. Anneal's four existing types can host all of these, but the *sandboxed page* type has to do most of the work unless a native "run code against tests" check is added.

### Cited Findings
- Parsons problems give "scrambled code blocks that must be placed in the correct order". Scores correlate with code-writing scores and less with tracing; grading is less ambiguous than for written code. [snippet] (empirical, mostly single-institution) — [Denny et al. 2008](https://unpaywall.org/10.1145%2F1404520.1404532); [Ericson et al. 2022, Parsons Problems and Beyond (ITiCSE WG review)](https://acris.aalto.fi/ws/portalfiles/portal/131069230/Parsons_Problems_and_Beyond_-_Systematic_Literature_Review_and_Empirical_Study_Designs_.pdf)
- The 2022 systematic review cautions that most Parsons work was "conducted at single institutions under unique conditions that are not easily replicated" and some studies "have been inconclusive". [snippet] — [Ericson et al. 2022](https://acris.aalto.fi/ws/portalfiles/portal/131069230/Parsons_Problems_and_Beyond_-_Systematic_Literature_Review_and_Empirical_Study_Designs_.pdf)
- Students given Parsons problems as scaffolding during write-code problems "spent significantly less time solving those problems" (2023 study). [snippet] — [NSF PAR copy](https://par.nsf.gov/servlets/purl/10432947)
- In the 2024 conviction study, Parsons ("sequence") performance had no clear prerequisite relationship with writing or explaining, while tracing did. [primary, via summary] — [arXiv:2410.12967](https://ar5iv.labs.arxiv.org/html/2410.12967)
- In that study, explain-in-plain-English items had to be graded manually; trace, reverse-trace, sequence and write items were autograded. [primary, via summary] — [arXiv:2410.12967](https://ar5iv.labs.arxiv.org/html/2410.12967)
- "Reverse trace" (given output, supply input) is used as a distinct item type alongside trace. [primary, via summary] — [arXiv:2410.12967](https://ar5iv.labs.arxiv.org/html/2410.12967)
- Isomorphic variants: the EDM 2024 course used 129 unique questions plus 80 isomorphic variants, and the authors recommend isomorphic questions to supply enough practice opportunities per KC. [primary, via summary] — [EDM 2024](https://educationaldatamining.org/EDM2024/proceedings/2024.EDM-long-papers.5/index.html)
- PrairieLearn generates variants in `server.py` from a seed, computing parameters and correct answers together; mastery homeworks allow unlimited retries on new variants. [snippet of official docs] — [PrairieLearn docs](https://docs.prairielearn.com/question/server/)
- Execute Program uses a single item type throughout: run-this-code-and-give-the-result, serving as both application and recall prompt. [primary: observer notes] — [Matuschak notes](https://notes.andymatuschak.org/zSsjk5UvNPGrYp8B6DEFCMS)
- CS2023's verb lists place "trace", "predict", "debug", "test" under Apply; "compare", "choose", "defend" under Evaluate; "write", "refactor", "design", "compose" under Develop. [primary] (consensus) — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)

### Inferences
Mapping to Anneal's current check types:

| Programming item | Skill (CS2023 level) | Fits existing Anneal type? | What is missing |
|---|---|---|---|
| Predict output / trace | Apply | Exact text answer | Answer normalisation (whitespace, quoting, `True` vs `true`); ideally the expected answer is *computed* by running the snippet, not hand-typed |
| Reverse trace (give an input that produces X) | Apply | Not exact-match — many correct answers | A predicate check: run the learner's input through the code |
| Spot the bug / which line | Apply / Evaluate | Multiple choice | Distractors from misconception catalogues |
| Explain in plain English | Explain | Self-graded against a criterion | Nothing; literature confirms this needs human (or rubric) grading |
| Parsons problem | between trace and write | Sandboxed page reporting a score | Could be a native type: ordered-list answer with optional distractor lines and indentation |
| Fill in the blank in code | Apply | Exact text, or predicate | Several correct fillings possible → predicate check |
| Write a function | Develop | Sandboxed page | A native "code + hidden tests" check; a score of tests-passed fraction |
| Compare two solutions / pick a data structure | Evaluate | Multiple choice or self-graded | Nothing |

- The single largest gap is a **predicate (executable) check**: correctness decided by running code — the learner's code against tests, or the learner's answer through a checker — rather than by string equality. Reverse-trace, fill-in-the-blank and code writing all need it. Anneal's sandboxed page can do this today, but each author would re-implement a runner; a declared `code` question type (language, starter code, tests, time limit) would make CS courses file-authorable.
- The second gap is **parameterised questions**: a generator that emits (prompt, answer) from a seed. Anneal's "several equivalent questions per node" is a hand-enumerated version of the same idea; a generator makes the variants genuinely isomorphic, which the Venables data suggests is needed for equivalence, and prevents answer memorisation of specific snippets — a known failure mode of spaced repetition on fixed code prompts.
- Partial credit is natural for code (fraction of tests passed) and Parsons (edit distance); Anneal's page type already reports a score, so the scheduler should have a defined mapping from score to pass/fail/grade.
- Because the four skills are distinct, a node's question pool should not mix modes if the questions are assumed equivalent: a trace item and a write item on "for loop" are not two questions for one atom.

### Gaps
- No quantitative validity evidence retrieved for output-prediction items specifically, nor for auto-graded unit-test items versus human-graded code.
- Ericson 2018 (efficiency of Parsons vs writing) not read; the efficiency claim above is from a 2023 scaffolding study seen only in snippet form.
- Runestone and CodingBat item formats not researched.
- No evidence gathered on how well long-interval spaced repetition works for *code-writing* items as opposed to recall items.

---

## 7. Granularity: concepts, plans/patterns, or both

### Takeaway
Two units of programming knowledge coexist in the literature: language constructs (syntax + semantics — "for loop") and plans/templates (stereotyped solutions — "accumulate a running total", "sentinel-controlled input"). Knowing constructs does not confer the ability to compose plans — that is the Rainfall result — so a CS course graph needs both kinds of node, with plan nodes requiring construct nodes.

### Cited Findings
- Soloway's Rainfall problem was proposed in the 1980s "to study how novices combine parts of a solution into one program"; its goals are taking input, summing, computing the average (which needs a count), and output. It has "a reputation for being surprisingly difficult" for CS1 students; a historical claim is that only 14% of Yale CS1 students solved it correctly. [snippet; the 14% is a second-hand quotation] (empirical) — [Soloway, Rainfall](https://www.cs.tufts.edu/~nr/cs257/archive/elliot-soloway/rainfall.pdf); [Seppälä et al. 2015, Do we know how difficult the Rainfall Problem is?](https://www.curriculumonline.ie/getmedia/8bb01bff-509e-48ed-991e-3ab5dad74a78/Seppletal-2015-DoweknowhowdifficulttheRainfallProblemis.pdf)
- Fisler (ICER 2014) notes Rainfall has been used in many studies "to explore plan composition and programming errors by novice programmers", and examines students from functional-first CS1 courses; Castro & Fisler (ICER 2017) study what drives students to select and switch their high-level program schema. [snippet] — [Fisler 2014, The Recurring Rainfall Problem](https://typeset.io/pdf/the-recurring-rainfall-problem-4w0k80zfy6.pdf); [Castro & Fisler 2017](https://franciscastro.github.io/pdf/prepub-icer-2017.pdf)
- Xie et al.'s theory separates exactly these two layers, each with a read and a write skill: semantics (tracing; writing syntax) and templates (comprehending templates; writing with templates). Templates are "reusable abstractions of programming knowledge". [snippet of abstract; structure confirmed by the 2024 paper's summary] — [Xie et al. 2019](https://faculty.washington.edu/ajko/papers/Xie2019IntroCSTheoryOfInstruction.pdf); [arXiv:2410.12967](https://ar5iv.labs.arxiv.org/html/2410.12967)
- Construct-level KCs are empirically viable: AST-node KCs (For, If, Return, …) give declining error curves given enough practice, but fit only modestly better than a single-KC model (RMSE 0.458 vs 0.476). [primary, via summary] (empirical) — [EDM 2024](https://educationaldatamining.org/EDM2024/proceedings/2024.EDM-long-papers.5/index.html)
- Recent KC-discovery work moves from single AST nodes to *pattern-based* KCs — recurring code structures learned from student code. [snippet] — [Pattern-based KC extraction](https://arxiv.org/html/2508.09281)
- Exercism's unit is the language-feature concept ("ideally teaches only one concept"; example slugs `basics`, `if-statements`, `numbers`), with patterns left to practice exercises. [primary] (maintainer consensus) — [Exercism syllabus docs](https://exercism.org/docs/building/tracks/syllabus); [concept exercises docs](https://exercism.org/docs/building/tracks/concept-exercises)
- CS2023's unit is the topic, coarser still, with several learning outcomes at different skill levels per topic. [primary] (consensus) — [CS2023 §1.3](https://csed.acm.org/wp-content/uploads/2024/04/1.3-Introduction-to-Knowledge-Model.pdf)
- Prerequisite-mining datasets operate at lecture-topic grain (about 130-250 concepts per subject area such as "data structures and algorithms"). [primary] — [Pan et al. 2017](https://keg.cs.tsinghua.edu.cn/jietang/publications/ACL17-Pan-et-al-Prerequisite-Relationship-MOOCs.pdf)

### Inferences

**Suggested node kinds for a CS course graph** (design inference from the above, not a finding):

1. **Fact / definition node** — terminology, complexity classes, API facts. Explain level. Exact, choice or self-graded checks. Behaves like a maths-course atom.
2. **Construct node** — the semantics of one language feature under the notional machine ("what does `for i in range(a, b)` do"). Apply level, checked by output prediction. This is the AST-node KC, and the level at which Execute Program and Exercism concepts sit.
3. **Plan / pattern node** — a stereotyped composition ("running total", "find max", "filter-then-aggregate", "sentinel loop"). Checked first by recognise/explain and Parsons, then by writing. `requires` the constructs it is built from (a true AND).
4. **Composition / problem node** — combining several plans (Rainfall = sentinel input + guarded filter + sum + count + divide-with-guard). Develop level, checked by code + tests. `requires` each plan. Probably not a single "memory atom" at all: better treated as a practice-only item that carries `practice` edges to its plans and constructs, rather than as a scheduled atom of its own.

**Edges**

- `requires` (AND) is a good fit for construct → plan → composition, where the dependency is structural. It is a poor fit for "explain → write" on the same content, where the evidence does not support a strict order.
- A **skill-mode axis** is orthogonal to the concept graph: the same construct or plan at trace / explain / arrange / write. Options: separate nodes linked by `requires` only from trace; or one node with mode-tagged question pools and per-mode state. The evidence that the modes are separately measurable favours separate scheduling state per mode.
- `practice` edges are *more* natural in programming than in maths: any write-level item exercises about 14 syntax-level KCs. But two cautions from the evidence: (a) a KC appearing in a solution may be exercised only trivially (declaring a list is not using one), so f should reflect how much the item *depends* on the earlier atom, and credit should probably flow only on success; (b) implicit practice does not reliably "trickle down" (Math Academy), so f must be authored per edge, not inferred from `requires`.
- Annotator agreement data (κ 0.3 with three strength levels) suggests authors cannot reliably distinguish many levels of f. Two or three discrete values is as much precision as hand-authoring supports.
- There is no evidence here for or against **OR prerequisites**. Exercism handles alternative solution paths by having the author pick one; that is compatible with AND-only edges.
- A **language-binding** relation is implied by Exercism's per-language concept trees: a language-neutral concept node plus per-language construct nodes, so that a second language reuses plan nodes but re-teaches constructs.
- A **misconception** link (question distractor → the misconception it diagnoses → remedial node) is supported by the existence of large catalogues, and would let a wrong multiple-choice answer route to a specific construct node rather than merely failing the current one.

**Granularity rule of thumb** consistent with the evidence: one node = one thing for which you can write several *isomorphic* small questions in a single mode. "For loop" fails this test (too many distinct behaviours); "`range(a, b)` excludes `b`" passes; "accumulator pattern with a for loop, write mode" passes. The EDM 2024 dose finding (about 60+ small problems for a clean curve, about 30 insufficient) suggests atoms should be small enough to be cheap to practise often.

### Gaps
- I did not retrieve a direct empirical comparison of concept-based vs plan-based student models on the same data (e.g. fit of pattern-KC vs AST-KC models). The 2025 pattern-based KC paper likely contains one; only its title and framing were seen.
- Soloway's original plan/goal papers, and quantitative Rainfall results (Seppälä's own success rates, Fisler's functional-CS1 results), were not read; the 14% Yale figure is a quotation of a quotation and should be checked before use.
- No published catalogue of "atomic" CS1 plans was retrieved (candidates to look for: Soloway & Ehrlich's plan library, Sajaniemi's roles of variables, Xie's template list, Iyer & Zilles' "pattern census" of CS1 exams).
- Whether spaced repetition of plan-level write items transfers to novel composition problems is, as far as I found, untested.
