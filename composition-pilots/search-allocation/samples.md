# Four search traces

Seed 66043571, marker in slot 0. All four runs use exactly the same six input trees, two unlabeled witnesses and two arguments per tree. Only the requested example outputs change. The English descriptions below are for readers. The solver receives no English task description.

The solver tries both bindings of the saved path call and pays for both. Each queue gets 32 attempts. The score uses the first 27, one complete layer. It estimates which queue will find an answer first. It stays fixed as the queues take turns. A proposal tries one instruction across the example batch. Execution of the final program is a separate operation.

## Inputs

| Demo | Start | Marker | Suffix | Directory reached by the path call |
|---|---|---|---|---|
| 1 | `checkout/p40/kid 0` | `go.cfg` | `.rs` | `checkout/p40/nested/out/next` |
| 2 | `checkout/p79/kid 0` | `go.cfg` | `.rs` | `checkout/p79/code` |
| 3 | `checkout/p44/kid 0/kid 1` | `path.txt` | `.py` | `checkout/p44/source folder` |
| 4 | `checkout/p21/kid 0/kid 1/kid 2` | `.build` | `.py` | `checkout/p21/code` |
| 5 | `checkout/p21/kid 0/kid 1` | `.build` | `.rs` | `checkout/p21/nested/out/next` |
| 6 | `checkout/p3/kid 0/kid 1/kid 2` | `.build` | `.rs` | `checkout/p3/code` |

## Count all files below the current directory

Six target outputs in demo order

```text
18
27
16
22
23
29
```

The configured queue scored 6.1%. The current queue went first after warmup.

| Stage | Current attempts | Configured attempts | Combined with binding checks |
|---|---:|---:|---:|
| Warmup | 32 | 32 | 66 |
| Fit | 33 | 32 | 67 |

Found `f7 count` in 67 proposals. One beam of width 384 used 35. The saved answer passed 48 fresh and 24 stress cases.

Expanded program on demo 1. The last column is the working directory.

```text
closure(entries)          28 paths                        checkout/p40/kid 0
filter(dir not)           18 paths                        checkout/p40/kid 0
sort                      18 paths                        checkout/p40/kid 0
count                     18                              checkout/p40/kid 0
```

First unseen project, starting in `checkout/p46/kid 0/kid 1` with `go.cfg` and `.hpp`. The prediction and reference agree on `28`.

## Count all files below the configured directory

Six target outputs in demo order

```text
19
27
22
23
24
18
```

The configured queue scored 98.7%. The configured queue went first after warmup.

| Stage | Current attempts | Configured attempts | Combined with binding checks |
|---|---:|---:|---:|
| Warmup | 32 | 32 | 66 |
| Fit | 32 | 33 | 67 |

Found `f14 f7 count` in 67 proposals. One beam of width 384 used 472. The saved answer passed 48 fresh and 24 stress cases.

Expanded program on demo 1. The last column is the working directory.

```text
closure(up)               4 paths                         checkout/p40/kid 0
filter(join0 file)        2 paths                         checkout/p40/kid 0
first                     checkout/p40                    checkout/p40/kid 0
cd                        checkout/p40                    checkout/p40
join0                     checkout/p40/go.cfg             checkout/p40
read                      'nested/out/next\n'             checkout/p40
trim                      'nested/out/next'               checkout/p40
resolve                   checkout/p40/nested/out/next    checkout/p40
closure(entries)          29 paths                        checkout/p40
filter(dir not)           19 paths                        checkout/p40
sort                      19 paths                        checkout/p40
count                     19                              checkout/p40
```

First unseen project, starting in `checkout/p46/kid 0/kid 1` with `go.cfg` and `.hpp`. The prediction and reference agree on `30`.

## Return sorted, distinct matching filenames

Six target outputs in demo order

```text
Bj808.rs | MiXeD0.rs | Shared.rs | Zed351.rs | _sub591.rs | dot780.rs | kk135.rs | pair.rs | repeated.rs | yh272.rs
!81Head.rs | Aaa205.rs | Aaa840.rs | MiX166.rs | MiX273.rs | Qz26.rs | Shared.rs | aBc267.rs | pair.rs | repeated.rs | yh689.rs
MiX55.py | MiXeD0.py | Shared.py | Zed408.py | Zed954.py | aBc93.py | kk250.py | pair.py | repeated.py | yh524.py | yh805.py
!83Head.py | Aaa365.py | Abc240.py | MiX999.py | Shared.py | Zed551.py | _sub906.py | aBc492.py | kk897.py | pair.py | repeated.py
Aaa910.rs | MiXeD0.rs | Mix0.rs | Qz54.rs | Shared.rs | _sub717.rs | dot117.rs | kk291.rs | repeated.rs | yh855.rs
!4Head.rs | MiX699.rs | Mix0.rs | Shared.rs | Zed867.rs | aBc401.rs | dot360.rs | pair.rs | repeated.rs
```

The configured queue scored 95.4%. The configured queue went first after warmup.

| Stage | Current attempts | Configured attempts | Combined with binding checks |
|---|---:|---:|---:|
| Warmup | 32 | 32 | 66 |
| Pause | 32 | 512 | 546 |
| Pause | 512 | 512 | 1,026 |
| Fit | 512 | 6,733 | 7,247 |

Found `f14 f8 map(base) unique sort` in 7,247 proposals. One beam of width 384 used 16,396. The saved answer passed 48 fresh and 24 stress cases.

Expanded program on demo 1. The last column is the working directory.

```text
closure(up)               4 paths                         checkout/p40/kid 0
filter(join0 file)        2 paths                         checkout/p40/kid 0
first                     checkout/p40                    checkout/p40/kid 0
cd                        checkout/p40                    checkout/p40
join0                     checkout/p40/go.cfg             checkout/p40
read                      'nested/out/next\n'             checkout/p40
trim                      'nested/out/next'               checkout/p40
resolve                   checkout/p40/nested/out/next    checkout/p40
closure(entries)          29 paths                        checkout/p40
filter(dir not)           19 paths                        checkout/p40
sort                      19 paths                        checkout/p40
filter(base ends1)        14 paths                        checkout/p40
map(base)                 14 names                        checkout/p40
                          repeated.rs | dot780.rs | repeated.rs | yh272.rs | repeated.rs | repeated.rs | Zed351.rs | _sub591.rs | pair.rs | pair.rs | kk135.rs | Shared.rs | Bj808.rs | MiXeD0.rs
unique                    10 names                        checkout/p40
                          repeated.rs | dot780.rs | yh272.rs | Zed351.rs | _sub591.rs | pair.rs | kk135.rs | Shared.rs | Bj808.rs | MiXeD0.rs
sort                      10 names                        checkout/p40
                          Bj808.rs | MiXeD0.rs | Shared.rs | Zed351.rs | _sub591.rs | dot780.rs | kk135.rs | pair.rs | repeated.rs | yh272.rs
```

First unseen project, starting in `checkout/p46/kid 0/kid 1` with `go.cfg` and `.hpp`. The prediction and reference agree on `.hidden.hpp | Aaa195.hpp | MiXeD0.hpp | Shared.hpp | Top File.hpp | _early.hpp | _marker.hpp | a.hpp | aBc15.hpp | dot85.hpp | kk218.hpp | pair.hpp | repeated.hpp | yh543.hpp | yh980.hpp | z.hpp`.

## Count immediate subdirectories here

Six target outputs in demo order

```text
9
11
8
10
11
9
```

The configured queue scored 69.5%. The configured queue went first after warmup.

| Stage | Current attempts | Configured attempts | Combined with binding checks |
|---|---:|---:|---:|
| Warmup | 32 | 32 | 66 |
| Pause | 32 | 128 | 162 |
| Pause | 128 | 128 | 258 |
| Pause | 128 | 512 | 642 |
| Fit | 433 | 512 | 947 |

Found `f2 filter(resolve dir) count` in 947 proposals. One beam of width 384 used 472. The saved answer passed 48 fresh and 24 stress cases.

Expanded program on demo 1. The last column is the working directory.

```text
entries                   13 paths                        checkout/p40/kid 0
map(base)                 13 names                        checkout/p40/kid 0
                          0aBc8 | 1Aaa349 | 2kk205.rs | MiX818.RS | dot14.rs | hold.rs.backup | part0 | part1 | part2 | part3 | yh354.rs | ~~last | ~~~
filter(resolve dir)       9 names                         checkout/p40/kid 0
                          0aBc8 | 1Aaa349 | 2kk205.rs | part0 | part1 | part2 | part3 | ~~last | ~~~
count                     9                               checkout/p40/kid 0
```

First unseen project, starting in `checkout/p46/kid 0/kid 1` with `go.cfg` and `.hpp`. The prediction and reference agree on `16`.
