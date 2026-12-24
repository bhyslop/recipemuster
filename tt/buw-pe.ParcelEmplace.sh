#!/bin/bash
set -- 'buk/buw0/buw0_workbench.sh' "$@"
exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
