---
title: Hosts with an event loop of their own (native)
authors: [bea4dev]
status: draft
issue:
touches: [ext.c-host]
requires: []
related: [native-target, exhaustion]
---

# 自分のイベントループを持つホスト（native）

## Summary

C のホストに関数を 2 つ足す．ウィンドウのように自分のループを持つホストが，ランタイムのスレッドの上でそのループを回し，その合間に Emela のタイマーや fiber を進められるようにする．

## Motivation

- ウィンドウの仕組みは，ふつう自分のループを持ち，制御を返さない．macOS では，それをプロセスの最初のスレッドで回すことも求める
- 今は別のスレッドで回すしかない．出来事のたびにスレッドを往復し，測った例では 1 往復に 0.1〜0.2 ms かかった．同じスレッドにすると，ボタンを押してから描く準備が済むまでが 0.23 ms から 0.07 ms になった

## Proposal

`emela.h` に足す．

```c
bool em_run_ready(void);

typedef struct em_wait { int fd; bool writes; } em_wait;
size_t em_waits(em_wait *to, size_t cap, int64_t *ms);
```

- ホストは，`em_after` のコールバックの中で自分のループに入り，そこから出てコールバックを終える
- `em_run_ready` は，イベントループが 2 回の待ちの間にすることを，待たずに行う：期限の来たタイマー，準備のできたファイル記述子，ほかのスレッドからの完了，順番を譲った fiber．起動が続くなら true を返す．false なら，ホストは自分のループを出る
- `em_waits` は，イベントループが何を待つかを返す：ファイル記述子（`to` に最大 `cap` 個）と，最初のタイマーまでのミリ秒（なければ -1）．戻り値は記述子の数
- どちらもランタイムのスレッドの外から呼ぶと，ほかの `em_` 関数と同じに abort する

## Compatibility

足すだけで，今のホストは変わらない．

## Implementation

`crates/emela-codegen-c/src/emela_runtime.c`．テストは `crates/emela-driver/tests/targets/c.rs` の `a_host_can_have_a_loop_of_its_own`．

## Alternatives

- **別のスレッドで回す**：今できること．往復の時間がかかり，macOS では向きが逆になる
- **ランタイムのループにホストの記述子を足す**：ループを差し替えられないホスト（macOS，Windows）では使えない

## Open questions

- Windows では記述子がファイルの番号ではない．native が Windows に対応するときの `em_wait` の形
