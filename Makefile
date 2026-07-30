.PHONY: build-rust gen-header run test clean help

RUST_DIR := rust
HEADER   := $(RUST_DIR)/target/nssh.h
DYLIB    := $(RUST_DIR)/target/release/libnssh_core.dylib
FLUTTER  := fvm flutter

# 默认目标
help:
	@echo "n-ssh 构建工具"
	@echo ""
	@echo "  make build-rust   编译 Rust cdylib (release)"
	@echo "  make gen-header    从 Rust FFI 生成 C header"
	@echo "  make build        完整构建 (Rust + header)"
	@echo "  make run          运行 Flutter 桌面应用 (macOS)"
	@echo "  make test         Rust 单元测试 + Flutter analyze"
	@echo "  make clean        清理构建产物"

# 编译 Rust cdylib (release)
build-rust:
	@echo "🔨 编译 Rust Core..."
	source "$$HOME/.cargo/env" && cd $(RUST_DIR) && cargo build --release
	@echo "✅ Rust 编译完成: $(DYLIB)"

# 生成 C header
gen-header: build-rust
	@echo "📋 生成 C header..."
	source "$$HOME/.cargo/env" && cd $(RUST_DIR) && cbindgen --config cbindgen.toml --crate nssh-core --output target/nssh.h
	@echo "✅ Header: $(HEADER)"

# 完整构建
build: gen-header
	@echo "✅ 构建完成"

# 运行 Flutter 应用 (macOS)
run: build
	@echo "🚀 启动 n-ssh..."
	$(FLUTTER) run -d macos

# 测试
test:
	@echo "🧪 Rust 单元测试..."
	source "$$HOME/.cargo/env" && cd $(RUST_DIR) && cargo test
	@echo "📝 Flutter 静态分析..."
	$(FLUTTER) analyze
	@echo "✅ 全部通过"

# 清理
clean:
	source "$$HOME/.cargo/env" && cd $(RUST_DIR) && cargo clean
	@echo "✅ 清理完成"
