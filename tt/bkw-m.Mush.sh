#!/bin/bash
set -- 'bkk/bk0/bkw_workbench.sh buuc_ownlog' "$@"
exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
