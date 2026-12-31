# Scientific references

Sources used for the multitree algorithms, now living in the standalone
[`mirt-core`](https://github.com/Ciriol/mirt) library (`grit-rs-core/src/model.rs`
re-exports `mirt_core::model::*`). Consulted 2026-12-13, revised 2026-12-31.
Raw notes: vault `src-35`.

| Source | Used for |
|---|---|
| Furnas, G. W. & Zacks, J. (1994). *Multitrees: Enriching and Reusing Hierarchical Structure*. CHI'94, Boston. | Definition of multitrees; subtree reuse (`duplicate_subtree`, `filter`) |
| Kirsh, D. (1994). *Celebrating Interdependence*. CHI'94. https://adrenaline.ucsd.edu/kirsh/Articles/In_Process/MultiTrees.pdf | Duality property (descendants AND ancestors of a node induce a tree); unique path between comparable nodes; no-diamond ⟺ unique path |
| Wikipedia. *Multitree*. https://en.wikipedia.org/wiki/Multitree | Equivalent definitions (reachable subgraph induces an undirected tree; butterfly network) |
| Aho, Hopcroft & Ullman (1973), LCA problem. https://en.wikipedia.org/wiki/Lowest_common_ancestor | `lowest_common_ancestor` |
| Fraigniaud, P. & Korman, A. (2009). *An Optimal Labeling Scheme for Ancestry Queries*. arXiv:0909.2733 | `is_ancestor` (interval labeling possible thanks to the multitree duality) |
| Dahlgaard, S., Knudsen, M. B. T. & Rotbart, N. (2014). *A Simple and Optimal Ancestry Labeling Scheme for Trees*. arXiv:1407.5011 | ancestry labeling, optimal label size (O(1) query variant) |
| arXiv:2208.04216 — *Exact Learning of Multitrees and Almost-Trees Using Path Queries* | `paths_between`, `canonical_hash` |
| Mills, K. A., Chandrasekaran, R. & Mittal, N. (2017). *Lexico-minimum Replica Placement in Multitrees*. arXiv:1709.05709 | multitree definition (reachable subgraph induces a tree); parameterization by number of roots |
| arXiv:2110.08876 — Frieze & Pegden, *Multitrees in random graphs* | `random_multitree` generator (neighbouring notion) |
| Demaine et al., *Confluently Persistent Tries for Efficient Version Control* | `meld` (union constrained to stay a multitree) |
| Graham, M. (1997/2001). *Exploring Multiple Trees through DAG Representations* / survey of multiple tree visualisation | graph/gtui visual exports |
