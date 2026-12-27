# worker notes demand-1ff70b0bf2e840f9ad6a489f95bb9d9d
- Plan: fix wheel/sdist NOTICE/LICENSE copy checks in gate.sh (names in wheel are pyrmathenergybasic-LICENSE-MIT? sdist duplicate NOTICE), verify tools/third_party_notices.py --check, check_notice_copies.py, npm/C copies.
- sdist: NOTICE added to set-aside list in build_sdist.sh; NOTICE required in sdist check. third_party_notices --check + check_notice_copies pass.
