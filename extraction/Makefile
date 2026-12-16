CUR_DIR  := $(dir $(abspath $(MAKEFILE_LIST)))
PACKAGE_NAME := $(lastword $(subst /, ,$(CUR_DIR)))

BUILD_TARGET := $(addprefix $(BUILD_DIR)/,$(PACKAGE_NAME))

$(BUILD_TARGET): 
	@echo "Building $(lastword $(subst /, ,$@)) into $(BUILD_DIR)"