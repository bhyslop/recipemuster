#!/bin/bash
set -- 'buk/buw0/buw_workbench.sh' "$@"
exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
