# .emelx の実験（Project Calyx）

## calyx-reloaded

このブランチ `calyx-reloaded` は，`experiment-emelx` の Calyx を今の main に取り込んだ改良版．native の UI（[AntiWebUI](https://github.com/bea4dev/AntiWebUI)）を Emela で書くために使う．ライブラリは別のリポジトリ `antiwebui-emelx` にある．

`experiment-emelx` から変わったこと

- main（0.29.3 の後，`a12cc075`）を取り込んだ．Tasks，Queue，generator，`Io`，`ensure` と一緒に `.emelx` を使える
- 状態は，書くのに券が要る `ReactiveState` にし，循環をコンパイルエラーにする（`antiwebui-emelx` の側）．下の `examples/calyx` は，元の `State` を使う JS の版のまま，今の std に合わせた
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

以下は `experiment-emelx` のときの文書．

Emela のソースに markup（XML 風の木）を書けるようにし，その上で UI を作れるかを確かめた実験．このブランチ `experiment-emelx` は emela のハードフォークで，main には戻さない．言語とコンパイラにも手を入れているので，試すときはこのブランチでコンパイラをビルドする．

```emel
fn counter() {
  Calyx.component(Model(count: 0), || {
    m <- State[Model]
    <row>
      <label>Count: #{m.get().count}</label>
      <button on_click={|| m.update(|x| Model(count: x.count + 1))}>+1</button>
    </row>
  })
}
```

- markup を書けるのは拡張子 `.emelx` のファイルだけ．markup は関数の呼び出しに脱糖される（`<button on_click={f}>+1</button>` は `button(on_click: || f, children: [|| text("+1")])`）．タグは普通の名前解決で fn に落ちるので，どのライブラリの markup かは import で決まる
- Calyx は `.emelx` で書く小さな UI ライブラリ．部品は 1 回だけ走り，状態を読んだ箇所（テキスト，属性，`<show>` の条件，子の木）だけが再実行される．仮想 DOM は持たない．状態は普通の `State` で，signal の型は無い

## ビルド

Rust（Cargo）と Node.js 22 以上が要る．リポジトリの根で:

```sh
cargo build -p emela-cli
# target/debug/emela ができる
```

以下では `EMELA=$PWD/target/debug/emela` としてから，例のディレクトリに移って動かす．

## 試す

### Calyx（`examples/calyx/`）

```sh
cd experiments/emelx/examples/calyx

# Node.js で，クリックの台本を流して各手順の後のページを HTML で出す
$EMELA run main.emelx

# ブラウザで．ビルドしてこのディレクトリを配信し，index.html を開く
$EMELA build main.emelx
python3 -m http.server 8000
# http://127.0.0.1:8000/index.html
```

ブラウザでは，入れ子の counter，`<show>` で出し入れする部品，時間切れかボタンで自分から閉じる通知，todo の一覧（足す，消す，並べ替える，入力）が 1 ページに並ぶ．

描画の負荷を測る:

```sh
$EMELA run main.emelx -- bench
# ヒープも見るとき（GC をかけてから測る）
node --expose-gc target/emela/js/main.mjs bench
```

`woken`（書き込みで起こした部品），`rerun`（走らせ直した binding），`made` `written` `placed` `replaced`（DOM の節点の生成，書き込み，出し入れ，差し替え），`ms`（CPU 時間），`heap` を出す．

| ファイル | 中身 |
|---|---|
| `calyx.emel` | ライブラリ本体（要素の fn，部品，描画，DOM の effect） |
| `dom.mjs` | DOM の側．ブラウザでは本物の DOM，Node.js では HTML を出す小さな DOM |
| `main.emelx` | 例と台本，ブラウザ用の `start` |
| `counter.emelx` | counter の部品と，状態を持たない部品 `badge` |
| `index.html` | ブラウザ用のページ |

### Vite で開発する（`examples/calyx-vite/`）

`.emelx` を書き換えるとブラウザに反映され（HMR．部品の状態は持ち越す），最初のページは Node.js で描いた HTML で届く（SSR と hydration）．plugin は `vite-plugin-calyx/`．詳しくは `NOTES-vite.md`．

```sh
cd experiments/emelx/examples/calyx-vite
npm install
EMELA=$EMELA npx vite          # http://localhost:5173/
EMELA=$EMELA npm run build     # dist/（描いた HTML 入り）と dist-ssr/（Node.js 用）
```

`app/calyx.emel` と `app/dom.mjs` は `examples/calyx/` へのシンボリックリンク．

### 最初の実験の例

```sh
cd experiments/emelx/examples/html_text && $EMELA run main.emelx   # 文字列を組み立てる markup
cd experiments/emelx/examples/counter && $EMELA run main.emelx     # 平らな項目の列で描く最初の counter
```

### 自分で書く

`.emelx` のファイルを作って `$EMELA run` するだけでよい．`emela fmt` で整形でき，LSP も `.emelx` を読む（エディタの設定は `.emel` だけを結び付けているので，`.emelx` を Emela として開くよう設定する）．Calyx を使うなら `examples/calyx/` に置くか，`calyx.emel` と `dom.mjs` を同じディレクトリに写す．

## このブランチで変えた言語とコンパイラ

どれも実験で，仕様（`spec/`）には入っていない．診断の番号（E15xx，E2115，W4410）は仮．詳しくは `NOTES.md` の各節．

- `.emelx`：markup の字句，構文，脱糖，`emela fmt` と LSP の対応
- 引数の既定値：`fn connect(host: String, port: Int = 5432)`．top-level の fn だけ
- 集合を型引数に取る型が自分を参照できる：`enum Node[R] { Element(children: List[fn() -> Node[R] uses { R }]) }`
- 型注釈の無い fn で，effect の集合を開いたまま推論する：`fn ticking() { wrap(|| t.tick()) }` が `Box[{ Tick, R }]` になる
- effect alias を `use` の引数に渡せる：`q <- Queue[Int]` のあと `drain(q)`
- W4410：親が子に渡した closure が，子の中で同じ型の状態を読んでしまう呼び出しの警告
- コンパイラの誤りの修正：`use` の引数を持つ関数型の値を closure が捕まえたときの E4405，`ceval` が集合の型引数を置き換えずに書き戻していた panic

## 文書

| ファイル | 中身 |
|---|---|
| `BRIEF.md` | 実験の目的と，最初に決めたこと |
| `NOTES-vite.md` | Vite の plugin，HMR，SSR（TASK-4A） |
| `NOTES.md` | 試したこと，結果，推す答えと理由．proposal の材料 |
| `HANDOFF.md` | 今の状態と，次にやること |
| `TASK-2.md`，`TASK-3A.md`，`TASK-3B.md` | 途中で各セッションに渡した指示 |

## 分かっている限界

- 再描画は状態 1 つ（`State[Model]` 丸ごと）の単位．一部の field だけを書いても，その状態を読む箇所はすべて走り直す
- 部品 1 つにつき約 12KB のメモリの上乗せがある
- 木を描き直すと DOM の節点を作り直すので，その中の入力欄は focus と打ちかけの文字を失う
- 一覧や枝替えは `<each>` や状態を読む子の thunk で書く．標準の `List.map` や `match` のまま書いて，キーや枝を保つ形にはなっていない
- ブラウザと Node.js（JS ターゲット）だけ．AntiWebUI（native）との接続はしていない
