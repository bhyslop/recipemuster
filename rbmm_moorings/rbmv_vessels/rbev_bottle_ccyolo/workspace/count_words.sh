#!/bin/bash
# Copyright 2026 Scale Invariant, Inc.
# SPDX-License-Identifier: Apache-2.0
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.
#
# count_words.sh — Count unique words in a text file
# Usage: ./count_words.sh <filename>

if [ -z "$1" ]; then
    echo "Usage: $0 <filename>"
    exit 1
fi

if [ ! -f "$1" ]; then
    echo "Error: File '$1' not found"
    exit 1
fi

echo "=== Word Frequency Analysis ==="
echo "File: $1"
echo

# Split into lowercase words, one per line, dropping punctuation and blanks
normalize() {
    tr '[:upper:]' '[:lower:]' < "$1" \
      | tr -cs "[:alnum:]'" '\n' \
      | sed "s/^'*//; s/'*\$//" \
      | grep -v '^$'
}

# Count unique words and sort by frequency (descending)
normalize "$1" \
  | sort \
  | uniq -c \
  | sort -rn \
  | head -20

echo
total_unique=$(normalize "$1" | sort -u | wc -l)
total_words=$(normalize "$1" | wc -l)

echo "Total unique words: ${total_unique}"
echo "Total words:        ${total_words}"
