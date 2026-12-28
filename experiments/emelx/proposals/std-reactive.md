---
title: Std.Reactive, states that computations follow
authors: [bea4dev]
status: draft
issue:
touches: [intro.experimental, lib.layers, api.std.reactive]
requires: []
related: [state-handler, rootstock, exhaustion]
---

# Std.Reactive：計算が追いかける状態

## Summary

実験的機能 `reactive` として，`Std.Reactive` を足す．計算が読んだ状態を覚えておき，それが書かれたら計算をやり直すための土台．画面のことは知らない．画面のライブラリがこの上に部品を作る．

## Motivation

- 画面のように，状態に合わせて何かを保つプログラムは，「何が変わったら何をやり直すか」を管理する．手で書くと，やり直しの漏れと，自分の書き込みでまた動く循環が起きる
- `State` を観測する handler でもできるが，状態を型だけで探すと，親と子が同じ型の状態を持つときに混ざる
- 速く作るには書き換えられる場所と，あとで呼ぶ関数に「置いた所の handler」を持たせることが要る．どちらも `Rootstock` にしかなく，std の外では書けない

## Proposal

### 利用者から見えるもの

```emel
pub effect ReadState[S] { fn get() -> S }
pub effect WriteState[S] {
  fn set(ticket: EventTicket, value: S) -> ()
  fn update(ticket: EventTicket, f: fn(S) -> S) -> ()
}
pub opaque type EventTicket uses Reactive
```

- `get` を呼んだ計算は，その状態を追いかける
- 書くには券（`EventTicket`）が要る．券は `turn` の中でだけ得られ，外へ持ち出せない（`[effect.escape]`，E4405）

### ライブラリから見えるもの

| | |
|---|---|
| `run(f)` | ループを開き，`f` に `Scope` を渡す．Async を要るので，計算（Immediate）の中では開けない（E4302） |
| `Writable(scope, initial)`，`Readable(held)` | 状態を開く handler |
| `held` `get` `peek` `put` `forget` | 券なしで変える値．`Scope` を持つ側のもの |
| `compute(scope, f)`，`follow(scope, reads, f, from, next)` | 計算と，読んだ状態が変わるたびのやり直し |
| `memo(scope, f)` | 計算の結果．違う結果になったときだけ，読んだ計算が動く |
| `fetched(scope, key, work)` | 待つ仕事の結果．古い鍵の返事は捨てる |
| `inner` `apart` `end_with` `within` `end` `on_end` | 範囲と片付け |
| `spawn(scope, f)`，`rest(scope)` | 範囲と一緒に終わるタスク |
| `listen(scope, id, f)`，`happened(scope, id)` | ホストの番号で届く出来事 |
| `turn(scope, f)` | 券を渡して出来事を処理する |
| `settle(scope)` | 変わった状態を追いかける計算を，残した順に，なくなるまで動かす |

### 守ること

- 計算は `follow` を呼んだ順にやり直す．自分より前に作られた状態だけを読む計算は，1 回の `settle` で状態がいくつ変わっても 1 回だけ動く
- 残した関数は，`follow` などを呼んだ所の handler で動く．どこから呼ばれても変わらない
- 範囲が終わると，そこに残した計算はもう動かない
- 計算の中から，追いかけている状態には書けない．`Scope` を持つライブラリが `turn` の中で外側の範囲に何かを残そうとすると，defect になる（残したものが券を持ち出せるため）

## Diagnostics

- 機能を有効にしていないモジュールで import すると E2004．注記と help で，有効にする方法を示す

## Compatibility

足すだけ．有効にしていないモジュールからは見えない．

## Implementation

- `crates/emela-core/lib/std/reactive.emel`
- `Rootstock.Kernel` に `bound` と `bound_task` を足した：関数に，今いる所の handler を持たせる．lowering は，`capture` などの引数と同じ包み方をする
- 1000 行の表で，Rust だけで書いた場合との差は，ほとんどの操作で 10 % より小さい（`antiwebui-emelx` の `bench/README.md`）

## Alternatives

- **独立した Pome**：`Rootstock.Kernel` を外へ開く必要がある．型の検査を外す `recast` も見えてしまう
- **状態を型だけで探す**（`m <- State[Model]`）：昔の Calyx のやり方．同じ型の状態が入れ子になると，近いほうを読む
- **画面の部品の型も std に置く**：部品の作りは画面によって違う．高階の型がないので，どの部品の型にも合う `scoped with` 用の関数は書けず，`ReactiveState` という名前の関数はライブラリが 1 つずつ書く

## Open questions

- `turn` の中で残すことを，defect ではなく型で断れるか．`Scope[R]` のように，残せる関数の R を型に持たせる案がある
- 名前（`Writable`，`Readable`，`held`，`turn`，`settle`）
- `listen` と `happened` は，番号で出来事を渡すホストのためのもの．std に要るか
