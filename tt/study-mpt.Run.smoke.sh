#!/bin/bash
set -- '../Study/study_workbench.sh' "$@"
exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
