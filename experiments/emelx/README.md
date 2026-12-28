# .emelx の実験（Project Calyx）

## calyx-reloaded

このブランチ `calyx-reloaded` は，`experiment-emelx` の Calyx を今の main に取り込んだ改良版．native の UI（[AntiWebUI](https://github.com/bea4dev/AntiWebUI)）を Emela で書くために使う．ライブラリは別のリポジトリ `antiwebui-emelx` にある．

### 入れる

Linux（x86_64，glibc 2.35 以降）と macOS（Apple silicon）．

```sh
curl -fsSL https://raw.githubusercontent.com/bea4dev/emela/calyx-reloaded/install.sh |
  EMELA_REPO=bea4dev/emela EMELA_VERSION=0.30.0-calyx.2 sh
```

`~/.emela/bin/emela` に入る（公式の emela と同じ場所なので，入れ替わる．別にするなら `EMELA_INSTALL_DIR` を付ける）．

### v0.30.0-calyx.1 から直したこと

- 引数に渡した effect alias（`drain(q)`）を，渡した先が持ち帰ると，with が終わった後の handler を呼べていた．その呼び出しの間だけのものにし，持ち帰ると E4405 になる
- `Std.Reactive` が WASM で trap していた
- 自分や同じ組の fn を，引数名を付けて，または既定値のある引数を省いて呼ぶと，E3103 になっていた
- 集合の型引数が 2 つある型で，通るはずのプログラムが E3201 や E4301 になる場合があった
- 集合の型引数を渡すだけの宣言が後ろにあると，「not supported yet」になっていた
- `emela new` が `[pome].emela` に，書けない番号（`0.30.0-calyx.1`）を書いていた

### 変わったこと

`experiment-emelx` から変わったこと


- main（0.29.3 の後，`a12cc075`）を取り込んだ．Tasks，Queue，generator，`Io`，`ensure` と一緒に `.emelx` を使える
- 状態は，書くのに券が要るものにし，循環をコンパイルエラーにする．追跡の土台は std の `Std.Reactive`（実験的機能 `reactive`，`crates/emela-core/lib/std/reactive.emel`）で，画面の部品と `ReactiveState` などの名前は `antiwebui-emelx` にある
- 状態を型だけで探す元の Calyx（`m <- State[Model]`）は，例，ベンチマーク，Vite の plugin と一緒に消した．`experiment-emelx` に残っている．`x <- E` という構文と `Std.State` は，Emela のもので，変えていない
- native のランタイムに，自分のループを持つホストのための `em_run_ready` と `em_waits` を足した
- 既定値を書けない所の診断を，E2115 から E2190（仮）に変えた．E2115 は仕様で別の意味になった
- main に未マージの修正 emela-lang/emela#1331 を取り込んだ．券のように使える範囲が決まった型を操作の引数に取る総称の effect で，build が止まるのを直す
- LSP でタグの属性の hover，定義へ移動，補完と，タグの中の文字の `#{}` の補完ができる（未マージの emela-lang/emela#1154 を取り込んだ）．Vim と Neovim の設定（`editors/nvim`）は `.emelx` のタグに色を付ける

### 足した構文

どれも実験で，仕様（`spec/`）には入っていない．診断の番号（E1511〜E1513）は仮．

```emel
fn cart() {
  scoped with count = ReactiveState(1), gift = ReactiveState(False)
  scoped with total = ReactiveMemo(|| count.get() * 500)
  <label>#{total.get()} 円</label>
}
```

- `scoped with 項目`：文．同じブロックの，それより後ろの文が with の本体になる．最後の文には書けない（E1511）
- `@opens(名前)`：top-level の fn に，`with` で開くための名前を付ける．`with x = 名前(引数) { 本体 }` は `f(引数, 最後の仮引数: |x| { 本体 })` に脱糖する
  - 名前は型の名前の仲間で，`import M.{名前}` で取り込む．`pub` は fn のものに従う
  - `x =` を書かなければ `|_|` になる
  - この形の項目がある with は，項目を書いた順に 1 つずつ入れ子にする．引数から，同じ with の前の項目の名前は見えない
  - handler と違い，本体を何度呼ぶか，どの結果の型にするかを fn が決められる．handler では書けない 2 つ（init の中の with で作った状態を持つ，E4405．effect の集合を型引数に取る，E4009）が要らなくなる
- 関数型の結果の集合に，単独の `use`：`fn(use State[S]) -> Node[{ use, M }]`．その関数型が受け取った capability が結果に残ることを表す．書かなければ，今までどおり結果に残せない（E4405）．関数型の結果の外に書くと E1512

合わせて直したもの

- W4410 が，名前でなく値で使う capability にも出ていた
- 集合の推論で，相手の集合に書いてある集合の型引数（`{ M, 変数 }` の `M`）まで変数に入れていた．そのため，`Immediate` の検査で誤りになることがあった
- 集合の型引数が 2 つある型（`Node[{ M, R }]`，`R: Immediate`）と比べるとき，足りない effect を先に書いてある方に入れていた．`Immediate` でない方に入れる．そのため，値を受け取る部品を，待つ部品（ボタン）の隣に置くと E4302 になっていた
- 名前を付けた closure と局所 fn が，券のような capability-bound な型（`type Ticket uses E`）の引数を取るとき，引数の型を書けば，どの capability のものも受け取れる：`add = |t: EventTicket| ...` を，2 つのボタンに渡せる．書かなければ，今までどおり E4405 で，書くよう勧める
- 引数の既定値に，その引数が使わない型引数の制約（`Q: Immediate`）が付いて，E4304 になっていた
- 集合の型引数が 2 つある型を結果に書いた部品が，受け取った子を別の部品へ渡せなかった（E4301）．どちらの変数にも入れられる effect は，ほかの制約がすでにどちらかへ入れていれば，もう一方へは入れない
- 変数に入れた markup（`x = <label />`）が，診断なしで「missing expression」になり，build が止まっていた

公式へ送るときの下書きは [`proposals/`](proposals/README.md) にある．

## 元の実験から残っているもの

`experiment-emelx` は，Emela のソースに markup（XML 風の木）を書けるようにし，その上で UI を作れるかを確かめた実験．

- markup を書けるのは拡張子 `.emelx` のファイルだけ．markup は関数の呼び出しに脱糖される（`<button on_click={f}>+1</button>` は `button(on_click: || f, children: [|| text("+1")])`）．タグは普通の名前解決で fn に落ちるので，どのライブラリの markup かは import で決まる
- 引数の既定値：`fn connect(host: String, port: Int = 5432)`．top-level の fn だけ
- 集合を型引数に取る型が自分を参照できる：`enum Node[R] { Element(children: List[fn() -> Node[R] uses { R }]) }`
- 型注釈の無い fn で，effect の集合を開いたまま推論する：`fn ticking() { wrap(|| t.tick()) }` が `Box[{ Tick, R }]` になる
- effect alias を `use` の引数に渡せる：`q <- Queue[Int]` のあと `drain(q)`
- W4410：親が子に渡した closure が，子の中で同じ型の状態を読んでしまう呼び出しの警告
- コンパイラの誤りの修正：`use` の引数を持つ関数型の値を closure が捕まえたときの E4405，`ceval` が集合の型引数を置き換えずに書き戻していた panic

どれも実験で，仕様（`spec/`）には入っていない．小さな例：

```sh
cargo build -p emela-cli
cd experiments/emelx/examples/html_text && ../../../../target/debug/emela run main.emelx   # 文字列を組み立てる markup
```

ほかの文書（`NOTES.md`，`HANDOFF.md`，`TASK-*.md` など）は，そのときの記録．消した Calyx のファイルを指しているところがある．
