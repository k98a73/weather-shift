#!/usr/bin/env bash
set -euo pipefail
repo=repos/k98a73/weather-shift
endpoint=$repo/branches/main/protection/required_status_checks
for file in .github/workflows/policy.yml scripts/policy.py; do
    gh api "$repo/contents/$file?ref=main" --silent
done
gh api "$repo/environments/human-approval" |
    jq -e '.can_admins_bypass == false and .deployment_branch_policy.protected_branches and
        ([.protection_rules[].reviewers[]?.reviewer.login] == ["k98a73"])' >/dev/null
checks=$(gh api "$endpoint" | jq -ce '
    select(.strict and (.checks | length > 0)) |
    {strict, checks: (.checks | map(select(.context != "Policy Check")) +
        [{"context":"Policy Check","app_id":15368}])}')
printf '%s\n' "$checks" | gh api -X PATCH "$endpoint" --input - --silent
gh api "$endpoint" | jq -e --argjson expected "$checks" '
    .strict and ((.checks | sort_by(.context)) == ($expected.checks | sort_by(.context)))'
