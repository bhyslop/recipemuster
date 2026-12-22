#!/bin/bash
set -- 'bkk/bk0/bkw_workbench.sh' "$@"
exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
