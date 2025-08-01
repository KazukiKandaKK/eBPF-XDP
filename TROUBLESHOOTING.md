# トラブルシューティングガイド

## よくある問題と解決方法

### 1. `linux/bpf.h` file not found エラー

**問題:** macOSでeBPFプログラムをコンパイルしようとしている
```
src/ebpf/dropworld.c:1:10: fatal error: 'linux/bpf.h' file not found
```

**解決方法:**
- **Docker環境を使用（推奨）:**
  ```bash
  ./scripts/run-docker.sh
  ```

- **Linux VMを使用:**
  ```bash
  ./scripts/install-vm.sh
  ```

- **Linux物理マシンまたはWSL2を使用**

### 2. 権限エラー

**問題:** eBPFプログラムのロードに失敗
```
Error: Permission denied (os error 13)
```

**解決方法:**
```bash
# root権限で実行
sudo ./target/release/dropworld -i eth0

# または
sudo -E cargo run --bin dropworld -- -i eth0
```

### 3. インターフェースが見つからない

**問題:** 指定したネットワークインターフェースが存在しない
```
Error: Interface eth0 not found
```

**解決方法:**
```bash
# 利用可能なインターフェースを確認
ip link show

# または
ifconfig -a

# 適切なインターフェース名を使用
sudo ./target/release/dropworld -i wlan0
```

### 4. カーネルヘッダーが見つからない

**問題:** Linux環境でもeBPFコンパイルに失敗
```
fatal error: 'linux/types.h' file not found
```

**解決方法:**
```bash
# カーネルヘッダーをインストール
sudo apt-get install linux-headers-$(uname -r)

# または開発用ヘッダー
sudo apt-get install linux-headers-generic
```

### 5. libbpf関連エラー

**問題:** Rustコンパイル時のlibbpfリンクエラー
```
error: failed to run custom build command for `libbpf-sys`
```

**解決方法:**
```bash
# 必要な開発ライブラリをインストール
sudo apt-get install libelf-dev zlib1g-dev pkg-config

# ビルドキャッシュをクリア
cargo clean
make clean
```

### 6. Docker環境での問題

**問題:** Docker内でeBPFプログラムが動作しない

**解決方法:**
```bash
# privilegedモードで実行（docker-compose.ymlで設定済み）
docker run --privileged --network host ...

# カーネルモジュールをマウント
-v /lib/modules:/lib/modules:ro
-v /sys/fs/bpf:/sys/fs/bpf:rw
```

### 7. XDP/TCプログラムのアタッチ失敗

**問題:** XDPプログラムがインターフェースにアタッチできない
```
Error: Failed to attach XDP program
```

**解決方法:**
```bash
# 既存のXDPプログラムを確認
sudo ip link show dev eth0

# 強制的にデタッチ
sudo ip link set dev eth0 xdp off

# ドライバーサポートを確認
ethtool -i eth0
```

### 8. マップ関連の問題

**問題:** BPFマップにアクセスできない
```
Error: Key not found in map
```

**解決方法:**
```bash
# マップの状態を確認
sudo bpftool map show

# マップの内容をダンプ
sudo bpftool map dump id <map_id>

# ピンされたマップを確認
ls -la /sys/fs/bpf/
```

### 9. デバッグ情報の取得

**eBPFプログラムのログを確認:**
```bash
# カーネルトレースを有効化
sudo mount -t debugfs debugfs /sys/kernel/debug

# eBPFのトレースを確認
sudo cat /sys/kernel/debug/tracing/trace

# リアルタイムでトレースを監視
sudo tail -f /sys/kernel/debug/tracing/trace
```

**ロード済みプログラムの確認:**
```bash
# プログラム一覧
sudo bpftool prog show

# 特定プログラムの詳細
sudo bpftool prog show id <prog_id>

# プログラムのバイトコード
sudo bpftool prog dump xlated id <prog_id>
```

### 10. パフォーマンス問題

**問題:** パケット処理が期待より遅い

**確認ポイント:**
```bash
# CPUアフィニティ設定
cat /proc/interrupts
sudo ethtool -L eth0 combined 4

# XDPモードの確認（Native vs Generic）
ip link show dev eth0

# パケット統計
cat /proc/net/dev
```

## 環境別のセットアップガイド

### Ubuntu 22.04 LTS
```bash
sudo apt-get update
sudo apt-get install -y build-essential llvm clang linux-headers-$(uname -r)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### CentOS/RHEL
```bash
sudo yum groupinstall "Development Tools"
sudo yum install clang llvm kernel-devel
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### WSL2 (Windows)
```bash
# WSL2でUbuntu使用
sudo apt-get update
sudo apt-get install -y build-essential llvm clang linux-headers-$(uname -r)

# 注意: WSL2のカーネルはeBPF機能が制限される場合があります
```

## サポートとリソース

- [eBPF Documentation](https://ebpf.io/)
- [XDP Tutorial](https://github.com/xdp-project/xdp-tutorial)
- [libbpf-rs Examples](https://github.com/libbpf/libbpf-rs)
- [BPF Compiler Collection](https://github.com/iovisor/bcc)