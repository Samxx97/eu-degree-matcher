SUB_PATTERN := Makefile

ROOT_DIR := $(abspath ./)
BUILD_DIR := $(abspath ./build)

DEPS := $(shell find $(ROOT_DIR) -maxdepth 2 -mindepth 2 -type f -name $(SUB_PATTERN)) 
PACKAGES := $(foreach dep,$(DEPS),$(lastword $(subst /, ,$(dir $(dep)))))

.PHONY: setup

all: setup $(PACKAGES:%=$(BUILD_DIR)/%)   

setup:
	@echo "setup for the packages $(PACKAGES)"
	mkdir -p $(BUILD_DIR)

-include $(DEPS)