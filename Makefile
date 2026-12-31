# 兼容原有的 make 用法，实际构建统一交给 cargo xtask。
ENV_FILE ?= .env
-include $(ENV_FILE)

SOURCE ?= template
BASE := $(patsubst %.typ,%,$(SOURCE))
export TITLE ?= Resume
export TYPST
OPEN ?= $(shell command -v xdg-open 2>/dev/null || command -v open 2>/dev/null)

.PHONY: all pdf png watch preview open check-tools clean
all: pdf

pdf:
	cargo xtask build "$(SOURCE)"

png watch:
	cargo xtask $@ "$(SOURCE)"

preview open: pdf
	@test -n "$(OPEN)" || { echo "请打开 $(BASE).pdf"; exit 1; }
	"$(OPEN)" "$(BASE).pdf"

check-tools:
	cargo xtask tools

clean:
	rm -f -- "$(BASE).png"
ifneq ($(abspath $(BASE).pdf),$(abspath template.pdf))
	rm -f -- "$(BASE).pdf"
endif
