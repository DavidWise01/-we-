# G256 — Phase XXXII sovereign evidence conservation freeze / HOLD
Temporal index 38424. .dlw

| Generation | Pinned Rust source | Git blob | Native run | Unit | Compile-fail |
|---|---|---|---|---:|---:|
| G249 | [source](https://github.com/DavidWise01/-we-/blob/4e8e0f91178bf64e58121ede37284f56cee5ebb6/rust/quartz/qa/g249/src/lib.rs) | a3acc01bcbdf1d82d687f8718f085f80e014c09d | [46755868429](https://github.com/DavidWise01/-we-/actions/runs/46755868429) | 17 | 7 |
| G250 | [source](https://github.com/DavidWise01/-we-/blob/1ff7b4fcb8eb5783b189a4e2ad29dbe7e6235447/rust/quartz/qa/g250/src/lib.rs) | 14b234756699eb31975fb1127fb4cbe2ba8e5655 | [46756750832](https://github.com/DavidWise01/-we-/actions/runs/46756750832) | 18 | 7 |
| G251 | [source](https://github.com/DavidWise01/-we-/blob/f9a3d6c40e3f535585e23d45272fb0d44564288f/rust/quartz/qa/g251/src/lib.rs) | 13627709c35150c6a652f939a556e70e55ed72c3 | [46757364764](https://github.com/DavidWise01/-we-/actions/runs/46757364764) | 18 | 7 |
| G252 | [source](https://github.com/DavidWise01/-we-/blob/ceb3942bcd5e39adaf616770ef12ecfa246c29a5/rust/quartz/qa/g252/src/lib.rs) | 38451b3be2a8c0c5044d2eb94fe1c87997035fae | [46761950263](https://github.com/DavidWise01/-we-/actions/runs/46761950263) | 18 | 7 |
| G253 | [source](https://github.com/DavidWise01/-we-/blob/5a219805fc29faf1b9a0e31e024432c5117cd0ca/rust/quartz/qa/g253/src/lib.rs) | 3854a5224e018bded083fb9be8fa1232f7499b9a | [46767885844](https://github.com/DavidWise01/-we-/actions/runs/46767885844) | 18 | 7 |
| G254 | [source](https://github.com/DavidWise01/-we-/blob/ddabd61d7aad1dc050cfa6282254aa98a039391b/rust/quartz/qa/g254/src/lib.rs) | e7a2270befcc6eff9b3f7f474ad583d3dd4c4e28 | [46768484955](https://github.com/DavidWise01/-we-/actions/runs/46768484955) | 20 | 7 |
| G255 | [source](https://github.com/DavidWise01/-we-/blob/e1d4c29efb05d465db5ef0281213155157975b86/rust/quartz/qa/g255/src/lib.rs) | 83562e03c36d099668a1db6f07a7684b08e3d9fe | [46774207512](https://github.com/DavidWise01/-we-/actions/runs/46774207512) | 20 | 7 |

129 unit + 49 compile-fail = 178 phase passing executions. 836 inherited + 178 = 1014 cumulative. Repeated regressions, not unique definitions. Seven source blobs recovered. G255 job 143095316023 confirms 20 unit and 7 compile-fail passes. G255 Pages run 46774253504 succeeded.

## Frozen evidence
G249 760-byte finality succession; G250 five finality writer interruption dispositions; G251 289-byte finality observation receipt; G252 typed raw evidence format with 442-byte overhead; G253 record-bounded replay; G254 exact byte ceiling and isolated benchmark; G255 384-byte unanimous raw finality. 8192-record and 67108864-byte ceilings independently qualified, not simultaneously filled. Six synthetic signed observations occupy exactly 64 MiB; underlying histories are not independently authenticated by those synthetic receipts. 145962060 configured combined persistent raw payload bytes including standalone envelopes, not measured allocation.

## Native measurements
G254 legacy 363.016 ms / 157132 KiB; stream 569.752 ms / 26132 KiB.
G255 legacy 359.708 ms / 157068 KiB; stream 557.464 ms / 26152 KiB.
Mean 361.362 vs 563.608 ms; 157100 vs 26142 KiB peak RSS. 83.36% lower peak RSS and 55.97% higher elapsed latency (ratio of means). Legacy authenticated replay plus exact reread versus streaming two authenticated replays; different verification policies, two measurements, no general speedup claim.

## Process interruption
Cumulative 252: 144 underlying transactions, 66 archived attempt writers, 30 finality writers, 12 raw evidence writers. Phase contribution 126: 42 underlying, 42 archived, 30 finality, 12 raw. Raw writer exact observed bytes 0,44,200,1082,1850,1850 in each of two runs. Process termination is not physical power loss.
Archived fracture suite: 10 runs x 705 = 7050 signed observation executions; 7030 incomplete-length executions. Finality suite: 5 x 761 = 3805 signed observations; 3795 incomplete-length executions. 1462 distinct incomplete lengths across the two formats. G255 unanimous finality accepted exact capacity, rejected duplicate signer, incorrect byte count and substitution against original fixed pin; alternate signed inventory accepted when trusted pin replaced.

## Residual HOLD
All fixture keys remain common-custody. No independent external custodian verified. Raw finality envelopes do not yet enforce sequential succession. Raw evidence retention authenticates caller-supplied bytes against signed receipts, not current source freshness or truth of synthetic observations. Record-bounded replay uses temporary frame-sized buffers; not constant memory. Cooperative locks do not protect against arbitrary noncooperating writers or ABA. Raw writer incomplete frames are rejected, not yet classified by a production read-only reconciliation interface. Full count and full byte ceilings separately tested. No automatic repair, overwrite, retry or promotion. Git-pinned freeze, not physical immutability.

## G257 / Phase XXXIII
Persistent raw finality succession with independently supplied genesis and expected head; bind exact raw ledger prefix byte counts, record counts, tips and digests. Qualify no-advance, truncation, reordered, stale, conflicting and re-signed checkpoints. Retain HOLD.

.dlw
