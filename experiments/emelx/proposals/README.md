# 公式へ送るときの下書き

`calyx-reloaded` の変更を emela-lang に送るための，はじめの下書き．実際に送ったものは，emela-lang/emela#1364〜#1366 と #1369，emela-lang/spec#98〜#100 と #102〜#104 にある．

言語や std の意味を変えるものは，[emela-lang/spec](https://github.com/emela-lang/spec) に提案し，Core team の 2 人が承認すると採用になる．`spec/` と `tools/spec` はその写しで，このリポジトリの PR で変えると CI が失敗する．提案は `ready for review` にする前に英語にする．

| 順 | もの | 出し方 |
|---|---|---|
| 1 | markup と関係のない不具合の修正 | 1 つずつ，このリポジトリへの PR |
| 2 | [`host-event-loop.md`](host-event-loop.md)：`em_run_ready` と `em_waits` | 提案 |
| 3 | [`std-reactive.md`](std-reactive.md)：`Std.Reactive` | 提案 |
| 4 | `.emelx`，引数の既定値，`scoped with`，`@opens`，結果の `use` | 方針の返事をもらってから，1 つずつ提案 |

## 入っている，ほかの人の作業

- `experiment-emelx`（Alliana さん）．文書に「main には戻さない」とある
- emela-lang/emela#1331（somnicattus さん，未マージ）
- emela-lang/emela#1154（Satoru314 さん，下書き）

## 提案の前に決めること

- 4 の機能は，設定なしで `.emel` でも動く．実験的機能（`[intro.experimental]`）にするなら，有効にする名前が要る
- 仮の診断番号：E1501〜E1503，E1511〜E1513，E2190，W4410
- W4410 は，型だけで一番近い状態を探す昔の Calyx のための警告．その Calyx はこのブランチから消したので，外してもよい

## メンテナへの文面

> `experiment-emelx` を現在の main に取り込み，native の UI ライブラリ（AntiWebUI）を Emela で書けるようにしたブランチ `calyx-reloaded` を作りました．未マージの #1331 と #1154 も，作者名を残して取り込んでいます．
>
> 足したものは次のとおりです．実装には Claude Code を使っています．
>
> - `Std.Reactive`（実験的機能 `reactive`）：状態と，それを読んだ計算の追跡．画面のことは知らず，JS と native で動きます．計算の中から状態に書く循環は，型検査で断ります
> - C ランタイムの `em_run_ready` と `em_waits`：ウィンドウのように自分のループを持つホストを，1 つのスレッドで動かすため
> - 構文：`scoped with`，`@opens`，関数型の結果の `use`
> - 型推論の修正
>
> まず独立した不具合の修正を小さな PR で送り，仕様に関わるものは emela-lang/spec に提案したいと考えています．次の 3 点を教えてください．
>
> 1. `.emelx` を将来 main に入れる可能性はありますか？
> 2. 状態の追跡を std に置くことは受け入れられそうですか？別のパッケージのほうがよいでしょうか？
> 3. それまでの間，フォークから `v0.30.0-calyx.1` のような試験版を配っても問題ありませんか？名前の希望はありますか？
