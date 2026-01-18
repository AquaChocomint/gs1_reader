# gs1_reader

---

医薬品などに印刷されているGS1コードを読み取ります。

対応しているバーコードはGS1データバー限定型です。

GS1データバー限定型合成シンボルなどを読み取っても下部の限定型のみが取得されます。

Rustの勉強を兼ねて作っているのでコードが醜いところ等があると思いますがご了承ください。

# Dependencies

---

このCrateはZxing-Cppを用いています。コンパイルにはcmake, g++, clangが必要です。

# Usage

---

第一引数に画像のパスを指定するとバーコードの情報が出力されます

```bash
cargo run path.jpg
```

# Example

---

セルベックス

<p>
    <img src="./sample/selbex.jpg">
    <img src="./result/selbex.png">
</p>

ロキソプロフェンNaテープ 100mg 「科研」

<p>
    <img src="./sample/loxoprofen_tape.jpg">
    <img src="./result/loxoprofen_tape.png">
</p>

ロキソプロフェンNa錠 60mg 「サワイ」

<p>
    <img src="./sample/loxoprofen_tablet.jpg">
    <img src="./result/loxoprofen_tablet.png">
</p>

# Issues

---

* 高解像度の画像では処理に時間がかかります

# Author

---

* AquaChocomint (korado531m7)

# License

---

"gs1_reader" is under [MIT license](https://en.wikipedia.org/wiki/MIT_License).