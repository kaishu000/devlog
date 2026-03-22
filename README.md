# devlog 📝

開発中の「今どこまでやったっけ？」を解決するCLIツール。

## インストール
```bash
cargo install --git https://github.com/あなたのユーザー名/devlog
```

## 使い方
```bash
# ログを追加
devlog add 'バリデーション実装完了'

# 今日のログを確認
devlog today

# 昨日のログを確認
devlog yesterday

# 過去7日分を確認
devlog log --day 7
```

## ログの保存場所

`~/.devlog/YYYY-MM-DD.md` に保存されます。
