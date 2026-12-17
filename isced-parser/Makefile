CUR_DIR  := $(lastword $(dir $(abspath $(MAKEFILE_LIST))))
PACKAGE_NAME := $(subst /, ,$(CUR_DIR))

BUILD_TARGET := $(addprefix $(BUILD_DIR)/,$(PACKAGE_NAME))

cargo-args := $(addprefix --manifest-path , $(CUR_DIR)Cargo.toml) $(addprefix --target-dir , $(BUILD_DIR))

$(BUILD_TARGET):
	@echo "Building $(lastword $(subst /, ,$@)) into $(BUILD_DIR)"
	cargo build $(cargo-args) --release