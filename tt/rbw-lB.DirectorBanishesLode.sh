#!/bin/bash
set -- 'rbk/rbw0/rbw_workbench.sh buuc_interactive' "$@"
exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
