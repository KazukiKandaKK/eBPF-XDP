# Rust eBPF/XDP 実装プロジェクト

eBPF（Extended Berkeley Packet Filter）とXDP（eXpress Data Path）を使用した高速パケット処理の学習・実装プロジェクトです。Rustプログラミング言語を使用してユーザー空間アプリケーションを実装し、C言語でeBPFカーネルプログラムを作成しています。

## 🚀 プロジェクト概要

このプロジェクトは、現代のLinuxカーネルの強力なネットワーク処理機能であるeBPF/XDPを学習するための実践的な教材です。以下の3つの主要なプログラムを通じて、パケット処理の基礎から応用までを段階的に学習できます。

## 📁 プロジェクト構造

```
├── src/
│   ├── ebpf/                    # eBPF Cプログラム
│   │   ├── dropworld.c          # 全パケットドロップ
│   │   ├── packet_counter.c     # パケットカウンタ
│   │   └── xdp_tc_stats.c       # XDP/TC統計追跡
│   ├── bin/                     # Rustユーザー空間アプリケーション
│   │   ├── dropworld.rs         # Dropworldクライアント
│   │   ├── packet_counter.rs    # パケットカウンタクライアント
│   │   └── xdp_tc_stats.rs      # XDP/TC統計クライアント
│   └── lib.rs                   # 共通ライブラリ
├── docker/                      # Docker環境
├── scripts/                     # セットアップスクリプト
├── target/                      # ビルド成果物
├── Cargo.toml                   # Rust設定
├── Makefile                     # ビルド設定
└── README.md                    # このファイル
```

## 🛠️ 実装されたプログラム

### 1. 🔥 Dropworld (`dropworld`)
**最もシンプルなXDPプログラム - すべてのパケットをドロップ**

- **目的**: XDPの基本動作を理解
- **機能**: 
  - 受信した全パケットを即座にドロップ（XDP_DROP）
  - プログラムのロード・アンロード
  - ネットワークインターフェースへのアタッチ・デタッチ
- **学習ポイント**: XDPの基本的なライフサイクル

### 2. 📊 パケットカウンタ (`packet_counter`)
**プロトコル別パケット統計を収集**

- **目的**: BPFマップとパケット解析の学習
- **機能**:
  - IPv4/IPv6プロトコルの識別と分類
  - プロトコル別パケット統計の収集
  - BPF_MAP_TYPE_PERCPU_ARRAYマップの使用
  - リアルタイム統計表示
- **学習ポイント**: パケット解析、BPFマップの使用方法

### 3. 🔄 XDP/TC統計追跡 (`xdp_tc_stats`)
**RX/TX双方向トラフィック統計**

- **目的**: XDPとTCの連携、高度なマップ操作
- **機能**:
  - RX（受信・XDP）とTX（送信・TC）の統計追跡
  - IPアドレスペア別のトラフィック分析
  - BPF_MAP_TYPE_HASHマップでのデータ共有
  - マップピンニング機能
- **学習ポイント**: 双方向処理、ハッシュマップ、プログラム間連携

## 🖥️ 環境要件

### ⚠️ 重要: プラットフォーム要件

このプロジェクトはLinuxカーネル固有の機能（eBPF/XDP）を使用するため、**Linux環境が必須**です。

### Linux以外のユーザー向け

#### 🐳 方法1: Docker（推奨）
```bash
# 簡単セットアップ
./scripts/run-docker.sh

# または手動で
docker-compose up --build -d
docker-compose exec ebpf-dev bash
```

#### 🖥️ 方法2: 仮想マシン（Multipass）
```bash
# VM作成・設定
./scripts/install-vm.sh

# VMにマウントして使用
multipass mount . ebpf-dev:/home/ubuntu/rust-ebpf-xdp
multipass shell ebpf-dev
cd ~/rust-ebpf-xdp
```

### Linuxユーザー向け

```bash
# 自動セットアップ
./scripts/setup-linux.sh

# または手動インストール
sudo apt-get install llvm clang gcc-multilib linux-headers-$(uname -r)
make install-deps
```

### 必要な依存関係

**システム要件:**
- Linux カーネル 4.18+ (eBPF機能が有効)
- LLVM/Clang 10+
- Linux headers
- libbpf

**Rustクレート:**
- `libbpf-rs`: libbpfのRustバインディング
- `libbpf-sys`: システムレベルlibbpfバインディング
- `anyhow`: エラーハンドリング
- `clap`: コマンドライン引数解析
- `tokio`: 非同期ランタイム

## 🔨 ビルド方法

### 全体ビルド
```bash
make all
```

### 段階的ビルド
```bash
# eBPFプログラムのみ
make ebpf

# Rustプログラムのみ
make rust

# 開発ビルド（デバッグ）
make dev
```

## 🚀 使用方法

### 前提条件
- **root権限が必要** (`sudo`)
- 有効なネットワークインターフェースの指定

### 1. Dropworld プログラム

```bash
# 基本使用法
sudo ./target/release/dropworld -i eth0

# デタッチ
sudo ./target/release/dropworld -i eth0 --detach

# ヘルプ
./target/release/dropworld --help
```

### 2. パケットカウンタ

```bash
# 基本使用法
sudo ./target/release/packet_counter -i eth0

# 表示間隔指定（5秒間隔）
sudo ./target/release/packet_counter -i eth0 -t 5

# プログラム停止: Ctrl+C
```

### 3. XDP/TC統計追跡

```bash
# XDPプログラムロード
sudo ./target/release/xdp_tc_stats -i eth0

# 別ターミナルでTCプログラム手動セットアップ
sudo tc qdisc add dev eth0 clsact
sudo tc filter add dev eth0 egress bpf da obj target/bpf/xdp_tc_stats.o sec tc

# クリーンアップ
sudo tc filter del dev eth0 egress
sudo tc qdisc del dev eth0 clsact
```

## 🔍 技術的特徴

### eBPF Cプログラム
- Linux eBPF仕様準拠
- 制限されたCサブセット使用
- カーネルベリファイア対応
- 厳密な境界チェック実装

### Rustユーザー空間
- libbpf-rsクレートによる型安全なeBPF操作
- 非同期プログラミング（Tokio）
- 包括的エラーハンドリング（anyhow）
- CLIインターフェース（clap）

### セキュリティと安全性
- 権限チェック機能
- インターフェース存在確認
- 適切なリソース管理
- Gracefulシャットダウン処理

## 🐛 デバッグとトラブルシューティング

### eBPFプログラムの診断

```bash
# ロード済みプログラム確認
sudo bpftool prog show

# マップ内容確認
sudo bpftool map dump id <map_id>

# カーネルログ確認
sudo cat /sys/kernel/debug/tracing/trace

# インターフェース確認
ip link show
```

### よくある問題と解決法

| 問題 | 解決方法 |
|------|----------|
| 権限エラー | `sudo`でroot権限で実行 |
| インターフェース未発見 | `ip link show`で有効なインターフェース確認 |
| コンパイルエラー | 依存関係の再インストール |
| ロードエラー | カーネルバージョンとeBPF機能確認 |
| TC filter エラー | 既存のfilterをクリア後再実行 |

詳細なトラブルシューティングは [TROUBLESHOOTING.md](./TROUBLESHOOTING.md) を参照してください。

## 📚 学習リソース

### 公式ドキュメント
- [Linux eBPF Documentation](https://www.kernel.org/doc/html/latest/bpf/)
- [libbpf-rs Documentation](https://docs.rs/libbpf-rs/)
- [XDP Tutorial](https://github.com/xdp-project/xdp-tutorial)

### 推奨学習順序
1. **Dropworld**: XDPの基本概念
2. **Packet Counter**: BPFマップとパケット解析
3. **XDP/TC Stats**: 高度なマップ操作と双方向処理

## 🤝 コントリビューション

このプロジェクトは学習目的で作成されていますが、改善提案やバグ報告は歓迎します。

1. Forkしてください
2. 新しいbranchを作成してください (`git checkout -b feature/amazing-feature`)
3. 変更をcommitしてください (`git commit -m 'Add some amazing feature'`)
4. branchにpushしてください (`git push origin feature/amazing-feature`)
5. Pull Requestを開いてください

## ⚖️ ライセンス

このプロジェクトはGPL-2.0ライセンスの下で公開されています。eBPFプログラムがLinuxカーネル内で実行されるため、GPL互換性が必要です。

詳細は [LICENSE](./LICENSE) ファイルを参照してください。

## 👨‍💻 作者

**Kazuki Kanda**
- GitHub: [@KazukiKandaKK](https://github.com/KazukiKandaKK)

## 🙏 謝辞

このプロジェクトは以下の優れたリソースに基づいて作成されました：

- Linux eBPF/XDP開発コミュニティ
- libbpf-rs プロジェクト
- XDPプロジェクトのチュートリアルとドキュメント

---

**学習の旅を楽しんでください！** 🎉

質問や問題がありましたら、GitHubのIssuesでお気軽にお声かけください。