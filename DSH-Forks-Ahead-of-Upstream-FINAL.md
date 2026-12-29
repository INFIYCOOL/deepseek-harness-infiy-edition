# DeepSeek Harness — Ahead-of-Upstream Inventory + Top 5 Major Forks

## Scope and method

- Input: the uploaded GitHub forks-page snapshot, captured **December 26, 2026 at 21:04:47 UTC**.
- The snapshot contains **1,001 fork repository URLs**, excluding the upstream repository and non-repository footer links.
- Compared each repository against `deepseek-ai:master` using GitHub commit comparison, with `HEAD` as the fork-side ref (GitHub resolves this to that repository’s default-branch HEAD).
- Inclusion rule: **`ahead_by > 0`**. The `behind_by` value does not affect inclusion.
- No source-code inspection or feature classification was performed.

## Supplementary: Top 5 most-starred active DSH forks

These five are added at the top because they are among the most prominent active direct forks of `deepseek-ai/deepseek-harness`. The ranking is based on the Forks Insights listing filtered to **Active**, **Period: 2 years**, and **Sort: Most starred**. Star counts below were refreshed from GitHub repository metadata on **December 27, 2026**. All five were verified as direct forks whose parent is `deepseek-ai/deepseek-harness`.

**Important scope distinction:** none of these five appears in the uploaded 1,001-repository MHT snapshot. They are supplemental additions and do not change the 1,001-repository coverage totals below. Four have a positive `ahead_by`; one has no common ancestor and therefore no comparable ahead count.

| Rank | Repository | Stars (Dec 27, 2026) | Commits ahead | Commits behind |
|---:|---|---:|---:|---:|
| 1 | [flaqai/open-deepseek-harness-desktop](https://github.com/flaqai/open-deepseek-harness-desktop) | 270 | **786** | 281 |
| 2 | [Ajwyunsx/deepseek-harness-mobile](https://github.com/Ajwyunsx/deepseek-harness-mobile) | 186 | **59** | 4,662 |
| 3 | [Foreverlearners-cpu/deepseek-harness-multi-user](https://github.com/Foreverlearners-cpu/deepseek-harness-multi-user) | 141 | **118** | 20,522 |
| 4 | [Akunimal/free-code-deepseek-harness](https://github.com/Akunimal/free-code-deepseek-harness) | 23 | No common ancestor | — |
| 5 | [FlyPB/deepseek-harness-BR](https://github.com/FlyPB/deepseek-harness-BR) | 12 | **9** | 17,716 |

Source for the popularity ordering: [Forks Insights — Most starred active forks](https://github.masuit.org/deepseek-ai/deepseek-harness/forks). Individual repository links above provide the current GitHub project pages.

### Combined inventory count

- **40 unique repository rows** in this document: 5 supplementary high-starred forks + 35 positive-ahead repositories from the captured 1,001.
- **39 repositories** have a confirmed positive ahead count across these 40 rows (35 from the snapshot + 4 supplemental forks).
- **1 supplemental repository** (`Akunimal/free-code-deepseek-harness`) could not be assigned an ahead count because GitHub reported no common ancestor.
- The original **1,001-repository snapshot accounting remains unchanged** and is reported separately below.

## Result

**35 repositories returned a positive ahead count.** Every one of the 1,001 captured repository entries was submitted for comparison; 998 comparisons returned a usable ahead count and 3 remained unresolved.

| Repository | Commits ahead |
|---|---:|
| [`salathleizhang/deepseek-harness-desktop`](https://github.com/salathleizhang/deepseek-harness-desktop) | 94 |
| [`Skyearn/deepseek-harness-app`](https://github.com/Skyearn/deepseek-harness-app) | 89 |
| [`Sakana-yuyu/deepseek-harness-desktop`](https://github.com/Sakana-yuyu/deepseek-harness-desktop) | 83 |
| [`liooil/deepseek-harness-desktop`](https://github.com/liooil/deepseek-harness-desktop) | 64 |
| [`PineKings/deepseek-harness`](https://github.com/PineKings/deepseek-harness) | 50 |
| [`Alexme9125/deepseek-harness-swiftui`](https://github.com/Alexme9125/deepseek-harness-swiftui) | 49 |
| [`NelsonLongxiang/deepseek-harness`](https://github.com/NelsonLongxiang/deepseek-harness) | 46 |
| [`DaviRain-Su/deepseek-harness`](https://github.com/DaviRain-Su/deepseek-harness) | 42 |
| [`aimierbear/TinyWhale`](https://github.com/aimierbear/TinyWhale) | 41 |
| [`trheyi/deepseek-harness`](https://github.com/trheyi/deepseek-harness) | 41 |
| [`zhangtyzzz/deepseek-harness`](https://github.com/zhangtyzzz/deepseek-harness) | 27 |
| [`IIXINGCHEN/deepseek-harness`](https://github.com/IIXINGCHEN/deepseek-harness) | 25 |
| [`Lsnsh/deepseek-harness`](https://github.com/Lsnsh/deepseek-harness) | 20 |
| [`AdonZhao/deepseek-harness`](https://github.com/AdonZhao/deepseek-harness) | 13 |
| [`jacksonon/deepseek-harness`](https://github.com/jacksonon/deepseek-harness) | 11 |
| [`exposir/deepseek-harness`](https://github.com/exposir/deepseek-harness) | 9 |
| [`Yuan-lai-ru-ci/deepseek-harness-desktop`](https://github.com/Yuan-lai-ru-ci/deepseek-harness-desktop) | 8 |
| [`M0dred/deepseek-harness`](https://github.com/M0dred/deepseek-harness) | 7 |
| [`c2j/deepseek-harness`](https://github.com/c2j/deepseek-harness) | 6 |
| [`lloydzhou/deepseek-harness`](https://github.com/lloydzhou/deepseek-harness) | 5 |
| [`Ox0400/deepseek-harness`](https://github.com/Ox0400/deepseek-harness) | 5 |
| [`Roarpeng/deepseek-harness`](https://github.com/Roarpeng/deepseek-harness) | 4 |
| [`MiaAI-Lab/deepseek-harness`](https://github.com/MiaAI-Lab/deepseek-harness) | 3 |
| [`koiwest/deepseek-harness`](https://github.com/koiwest/deepseek-harness) | 3 |
| [`shikunpneg/shikunpunk-deepseek-harness`](https://github.com/shikunpneg/shikunpunk-deepseek-harness) | 3 |
| [`caoyacheng/deepseek-harness`](https://github.com/caoyacheng/deepseek-harness) | 2 |
| [`yinlu01/deepseek-harness`](https://github.com/yinlu01/deepseek-harness) | 2 |
| [`111453d/deepseek-harness`](https://github.com/111453d/deepseek-harness) | 1 |
| [`595998300/deepseek-harness`](https://github.com/595998300/deepseek-harness) | 1 |
| [`AkiraXie/deepseek-harness`](https://github.com/AkiraXie/deepseek-harness) | 1 |
| [`MaxwellGengYF/deepseek-harness`](https://github.com/MaxwellGengYF/deepseek-harness) | 1 |
| [`mrchou1/deepseek-harness`](https://github.com/mrchou1/deepseek-harness) | 1 |
| [`ntygod/deepseek-harness`](https://github.com/ntygod/deepseek-harness) | 1 |
| [`zerob13/deepseek-harness`](https://github.com/zerob13/deepseek-harness) | 1 |
| [`zhangyy0423/deepseek-harness`](https://github.com/zhangyy0423/deepseek-harness) | 1 |

## Coverage accounting

| Outcome | Count |
|---|---:|
| Positive `ahead_by` | **35** |
| Successfully compared, `ahead_by = 0` | **963** |
| No common ancestor; ahead count unavailable | **2** |
| Repository unavailable (GitHub returned 404) | **1** |
| **Total captured repositories** | **1,001** |

### Unresolved comparisons

- [`kaikaikid/deepseek-harness-kai`](https://github.com/kaikaikid/deepseek-harness-kai) — capture entry 426; GitHub compare returned `No common ancestor between deepseek-ai:master and HEAD`. Not counted as zero-ahead or positive-ahead.
- [`Ringlingo/dsh-desktop-lite`](https://github.com/Ringlingo/dsh-desktop-lite) — capture entry 685; GitHub compare returned `No common ancestor between deepseek-ai:master and HEAD`. Not counted as zero-ahead or positive-ahead.
- [`SgfKrc/deepseek-harness`](https://github.com/SgfKrc/deepseek-harness) — capture entry 720; GitHub compare and repository metadata fetch both returned HTTP 404. Not counted as zero-ahead.

## Important interpretation

`ahead_by` is the GitHub compare endpoint’s count of commits on the fork-side ref that are not contained in the upstream base, relative to their common history. A repository may also be many commits behind and still appear in this table. The two no-common-ancestor cases cannot be given a meaningful ahead count by this comparison, and the 404 repository could not be checked.

**This is an ahead-count inventory only.** The 35 repositories are not ranked by usefulness, and their commits have not been reviewed for content or quality.
