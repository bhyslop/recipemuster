#!/bin/bash
set -- '../vov_veiled/rbv0/rbvw_workbench.sh buuc_nolog' "$@"
exec "${BASH_SOURCE[0]%/*}/z-coachman.sh" "${0##*/}" "${@}"
