# Graph Report - family-care  (2026-12-03)

## Corpus Check
- 27 files · ~77,522 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .example 1, .css 1)

## Summary
- 665 nodes · 1733 edges · 34 communities (28 shown, 6 thin omitted)
- Extraction: 83% EXTRACTED · 17% INFERRED · 0% AMBIGUOUS · INFERRED: 286 edges (avg confidence: 0.95)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `845d3761`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- main.py
- 🌿 [기술레포트] 우리가족챙기기 (Family Care) 시스템 아키텍처 및 구현 검증 보고서
- write_audit_log
- setTransitOrigin
- openLoginModal
- loadFavorites
- location.py
- app.js
- family-care
- manifest.json
- submitFamilyLogin
- 15. 사용자 버그레포트 6종 정밀 해결 및 핀/검색/즐겨찾기 고도화 (v1.3.7)
- api_route
- delete_favorite_restaurant
- autoDetectUserLocation
- loadChatMessages
- [사례 23: Phase 3 성능·비동기 병렬화·PWA 오프라인 캐싱·Request Storm 차단 & 코어 모듈화 (v1.7.0)]
- showToast
- ⏱️ 단계별 개발 타임라인
- 🌿 우리가족챙기기 (Family Care)
- executeRestSearch
- sw.js
- auth.py
- initSheetGestures
- get_db_connection
- push.py
- get_shortcut_configs
- initPinchToZoomEngine
- get_user_by_token
- get_location_history
- add_security_headers
- quickAddFavoritePlace
- update_gps_permission_status
- verify_shortcut_key

## God Nodes (most connected - your core abstractions)
1. `get_db_connection()` - 48 edges
2. `📅 프로젝트 기본 정보` - 44 edges
3. `🌿 [기술레포트] 우리가족챙기기 (Family Care) 시스템 아키텍처 및 구현 검증 보고서` - 35 edges
4. `showToast()` - 28 edges
5. `📌 목차` - 27 edges
6. `loadFavorites()` - 23 edges
7. `async_http_get_json()` - 23 edges
8. `set_cached_data()` - 22 edges
9. `reverse_geocode()` - 20 edges
10. `autoDetectUserLocation()` - 20 edges

## Surprising Connections (you probably didn't know these)
- `4) 앱 실행 시 내 위치 자동 감지 및 날씨/지역 자동 동기화` --references--> `autoDetectUserLocation()`  [INFERRED]
  기술레포트.md → frontend/static/app.js
- `19. 초기 화면 위치 고정 및 타 지역 교통·병원·약국·식당 평내 고착 해결 (`v1.8.0`)` --references--> `autoDetectUserLocation()`  [INFERRED]
  트러블슈팅.md → frontend/static/app.js
- `5) 버그 5: 메인 즐겨찾기 목록에서 식당의 수정(✏️) 및 삭제(🗑️) 미표시 문제` --references--> `loadFavorites()`  [INFERRED]
  기술레포트.md → frontend/static/app.js
- `1) 목록 선택 시 단일 핀 강조 포커스 & 우리 집(내 위치) 마커 연동` --references--> `clearCategoryMarkers()`  [INFERRED]
  기술레포트.md → frontend/static/app.js
- `3) 해결 조치 (Remediation)` --references--> `get_transit_routes()`  [INFERRED]
  기술레포트.md → backend/services/transit.py

## Import Cycles
- None detected.

## Communities (34 total, 6 thin omitted)

### Community 0 - "main.py"
Cohesion: 0.09
Nodes (26): get_audit_logs(), api_admin_audit_logs(), api_chat_rooms(), api_culture(), api_health(), api_location_family(), api_location_reverse_geocode(), api_places_favorite_add() (+18 more)

### Community 1 - "🌿 [기술레포트] 우리가족챙기기 (Family Care) 시스템 아키텍처 및 구현 검증 보고서"
Cohesion: 0.04
Nodes (47): 10. v1.3.2 고도화 & 카카오 개발자 콘솔 개편 UI 도메인 정식 등록 완결, 13. v1.3.5 고도화: 단일 핀 포커스, 즐겨찾기 수정/삭제, 축제 내주변 한정, 앱 시작시 자동 위치/날씨 동기화 및 식당 검색 엔진 개편, 17. 카카오버스 정답 일치 및 버스 운행 방향(호평동 vs 서울) 양방향 완비 (v1.3.9), 19. 즐겨찾기 순서 재정렬 및 단일 핀 포커스·지도 뷰포트 쾌적화 고도화 (v1.4.1), 1) 개요 및 사용자 요구사항, 1. 개요 및 프로젝트 목표, 1) 결함 현상 (Symptom), 1) 결함 현상 (Symptom) (+39 more)

### Community 2 - "write_audit_log"
Cohesion: 0.18
Nodes (17): write_audit_log(), api_auth_login(), api_auth_logout(), api_chat_send(), api_location_manual_set(), api_location_request_ping(), api_location_shortcut_rotate(), api_location_shortcut_webhook() (+9 more)

### Community 3 - "setTransitOrigin"
Cohesion: 0.09
Nodes (55): calcDistanceKm(), clearCategoryMarkers(), clearCategoryRouteLine(), clearTransitRouteLine(), drawRouteFromHome(), dropCustomTransitPin(), filterHospitalList(), findNearestBusStop() (+47 more)

### Community 4 - "openLoginModal"
Cohesion: 0.29
Nodes (7): openLoginModal(), renderFamilyLoginGrid(), selectLoginAccount(), updateLoginModalFooter(), 14. 화면 터치 및 메뉴 동작 무반응 긴급 결함 RCA 및 핫픽스 (v1.3.6), 1) 결함 현상 (Symptom), 2) 근본 원인 분석 (RCA - Root Cause Analysis)

### Community 5 - "loadFavorites"
Cohesion: 0.20
Nodes (16): focusFavoritePlaceById(), focusFavoriteRestaurantById(), focusFavoriteTransitRouteById(), isHospitalCategory(), isRestaurantCategory(), isTransitCategory(), loadFavorites(), openCategoryDetail() (+8 more)

### Community 6 - "location.py"
Cohesion: 0.08
Nodes (42): calculate_distance_km(), haversine_distance(), wgs84_to_kma_grid(), get_cached_data(), set_cached_data(), async_http_get_bytes(), async_http_get_json(), async_http_post_json() (+34 more)

### Community 7 - "app.js"
Cohesion: 0.06
Nodes (39): AppState, checkPwaDisplayMode(), closeKakaoKeyModal(), closeManualLocationModal(), closeRouteModal(), closeSafetyModal(), copyShortcutText(), dismissPwaBanner() (+31 more)

### Community 8 - "family-care"
Cohesion: 0.10
Nodes (20): context, dockerfile, build, container_name, name, environment, healthcheck, image (+12 more)

### Community 9 - "manifest.json"
Cohesion: 0.14
Nodes (13): background_color, categories, description, display, display_override, icons, id, name (+5 more)

### Community 10 - "submitFamilyLogin"
Cohesion: 0.33
Nodes (6): applyUserTextSizePreference(), closeLoginModal(), logoutFamily(), setTextSizeMode(), toggleTextSize(), updateHeaderUserUI()

### Community 11 - "15. 사용자 버그레포트 6종 정밀 해결 및 핀/검색/즐겨찾기 고도화 (v1.3.7)"
Cohesion: 0.17
Nodes (12): executeHospitalSearch(), renderCultureDetail(), renderHospitalDetail(), renderHospitalDetailContent(), switchCultureScope(), 15. 사용자 버그레포트 6종 정밀 해결 및 핀/검색/즐겨찾기 고도화 (v1.3.7), 3) 버그 3: 식당 및 약국 검색이 안 되는 문제 ("검색 통신 중 오류가 발생했습니다"), 4) 버그 4: 전국 축제보기 메뉴 버튼이 실행되지 않는 문제 (+4 more)

### Community 12 - "api_route"
Cohesion: 0.33
Nodes (3): serve_favicon(), serve_manifest(), serve_sw()

### Community 13 - "delete_favorite_restaurant"
Cohesion: 0.29
Nodes (6): api_places_favorite_update(), api_restaurant_update(), api_transit_update(), delete_favorite_restaurant(), update_favorite_restaurant(), 사례 5: 인라인 JSON 이스케이프 구문 오류 및 식당 CRUD 부재 결함

### Community 14 - "autoDetectUserLocation"
Cohesion: 0.11
Nodes (39): db_session(), acquireBestPosition(), autoDetectUserLocation(), checkChildSafetySummary(), closeWhatsNewModal(), dismissWhatsNewForever(), initApp(), isChildUser() (+31 more)

### Community 15 - "loadChatMessages"
Cohesion: 0.17
Nodes (12): getKakaoJsKey(), handleChatKeyDown(), handleUrlActionParams(), loadChatMessages(), loadKakaoSdk(), openChatDrawer(), openChatMessageLocationMap(), openChatMessageLocationMapById() (+4 more)

### Community 16 - "[사례 23: Phase 3 성능·비동기 병렬화·PWA 오프라인 캐싱·Request Storm 차단 & 코어 모듈화 (v1.7.0)]"
Cohesion: 0.23
Nodes (12): require_admin(), require_parent(), calcHaversineMeters(), escapeHtml(), getKSTDateTimeString(), requireFamilyLogin(), 32.1 보안 아키텍처 개선 내역, 32. Phase 2 엔터프라이즈급 보안·인증·RBAC·XSS 방어 & 감사 로깅 하드닝 (v1.6.0) (+4 more)

### Community 17 - "showToast"
Cohesion: 0.19
Nodes (17): closeBusAlarmModal(), closeEditFavoriteModal(), closeSelectedPlaceCard(), deleteFavoritePlace(), deleteFavoriteRestaurant(), deleteTransitRoute(), playBusAlertChime(), removeBusAlarm() (+9 more)

### Community 18 - "⏱️ 단계별 개발 타임라인"
Cohesion: 0.08
Nodes (27): checkAppVersionUpdate(), isServerVersionNewer(), openEditPlaceModal(), openEditPlaceModalById(), openEditTransitModal(), openEditTransitModalById(), openRouteModal(), selectStartStation() (+19 more)

### Community 19 - "🌿 우리가족챙기기 (Family Care)"
Cohesion: 0.33
Nodes (5): 🐳 Docker & Synology Portainer 배포, 🎨 UX/UI 디자인 컨셉, 🚀 빠른 시작 (Local Test), 🌿 우리가족챙기기 (Family Care), 🌟 주요 핵심 기능 (6대 위젯)

### Community 20 - "executeRestSearch"
Cohesion: 0.33
Nodes (6): buildRestaurantListHtml(), executeRestSearch(), getOriginShortName(), quickRestSearch(), renderRestaurantDetail(), 사례 3: 전역 헬퍼 함수 미정의로 인한 통신 오류 예외 (ReferenceError: showToast)

### Community 22 - "auth.py"
Cohesion: 0.26
Nodes (7): authenticate_user(), _check_rate_limit(), _clear_login_failures(), generate_token(), hash_password(), _record_login_failure(), verify_with_haru_quiz()

### Community 23 - "initSheetGestures"
Cohesion: 0.26
Nodes (11): closeCategoryDetail(), collapseSheet(), expandSheet(), initSheetGestures(), onTouchEnd(), toggleSheetExpand(), 1) 개요 및 사용자 요구사항, 24. 바텀 시트 위로 올려 전체화면 제스처 & 부모님(엄마/아빠) 큰 글씨 가독성 모드 패치 (v1.4.5) (+3 more)

### Community 24 - "get_db_connection"
Cohesion: 0.10
Nodes (36): delete_cached_data(), get_db_connection(), init_db(), get_family_locations(), add_favorite_place(), remove_favorite_place(), toggle_favorite_place(), update_favorite_place() (+28 more)

### Community 25 - "push.py"
Cohesion: 0.10
Nodes (19): api_chat_messages(), api_push_vapid_public_key(), serve_index(), get_messages(), send_message(), request_child_ping(), set_pending_ping(), get_or_create_vapid_keys() (+11 more)

### Community 27 - "initPinchToZoomEngine"
Cohesion: 0.27
Nodes (10): applyPageZoom(), getTouchDistance(), initPinchToZoomEngine(), resetPageZoom(), updateZoomIndicator(), 1) 개요 및 사용자 요구사항, 25. 두 손가락 핀치 줌(Pinch-to-Zoom) 화면 확대 및 원클릭 리셋 엔진 패치 (v1.4.6), 2) 근본 원인 분석 (RCA) (+2 more)

### Community 30 - "get_user_by_token"
Cohesion: 0.15
Nodes (12): api_auth_family(), api_auth_heartbeat(), api_auth_me(), _extract_bearer_token(), get_app_init(), optional_auth(), require_auth(), get_family_members_list() (+4 more)

### Community 40 - "quickAddFavoritePlace"
Cohesion: 0.19
Nodes (15): loadStoredSession(), quickAddFavoriteFestivalById(), quickAddFavoriteHospitalById(), quickAddFavoriteHospitalByName(), quickAddFavoritePlace(), quickAddFavoriteRestaurantById(), quickAddFavoriteRestaurantByName(), toggleFavoritePlace() (+7 more)

## Knowledge Gaps
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `📅 프로젝트 기본 정보` connect `get_db_connection` to `setTransitOrigin`, `loadFavorites`, `location.py`, `15. 사용자 버그레포트 6종 정밀 해결 및 핀/검색/즐겨찾기 고도화 (v1.3.7)`, `autoDetectUserLocation`, `[사례 23: Phase 3 성능·비동기 병렬화·PWA 오프라인 캐싱·Request Storm 차단 & 코어 모듈화 (v1.7.0)]`, `showToast`, `⏱️ 단계별 개발 타임라인`, `executeRestSearch`, `initSheetGestures`, `push.py`, `initPinchToZoomEngine`, `get_user_by_token`?**
  _High betweenness centrality (0.214) - this node is a cross-community bridge._
- **Are the 43 inferred relationships involving `📅 프로젝트 기본 정보` (e.g. with `delete_cached_data()` and `init_db()`) actually correct?**
  _`📅 프로젝트 기본 정보` has 43 INFERRED edges - model-reasoned connections that need verification._
- **Should `main.py` be split into smaller, more focused modules?**
  _Cohesion score 0.08558558558558559 - nodes in this community are weakly interconnected._
- **Why does `🌿 [기술레포트] 우리가족챙기기 (Family Care) 시스템 아키텍처 및 구현 검증 보고서` connect `🌿 [기술레포트] 우리가족챙기기 (Family Care) 시스템 아키텍처 및 구현 검증 보고서` to `setTransitOrigin`, `openLoginModal`, `loadFavorites`, `quickAddFavoritePlace`, `15. 사용자 버그레포트 6종 정밀 해결 및 핀/검색/즐겨찾기 고도화 (v1.3.7)`, `autoDetectUserLocation`, `[사례 23: Phase 3 성능·비동기 병렬화·PWA 오프라인 캐싱·Request Storm 차단 & 코어 모듈화 (v1.7.0)]`, `⏱️ 단계별 개발 타임라인`, `initSheetGestures`, `get_db_connection`, `push.py`, `initPinchToZoomEngine`?**
  _High betweenness centrality (0.129) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `showToast()` (e.g. with `3) 버그 3: 식당 및 약국 검색이 안 되는 문제 ("검색 통신 중 오류가 발생했습니다")` and `6) 버그 6: 즐겨찾기 삭제 중 "삭제 중 오류가 발생했습니다" 팝업 결함`) actually correct?**
  _`showToast()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `🌿 [기술레포트] 우리가족챙기기 (Family Care) 시스템 아키텍처 및 구현 검증 보고서` be split into smaller, more focused modules?**
  _Cohesion score 0.041666666666666664 - nodes in this community are weakly interconnected._
- **Why does `set_cached_data()` connect `location.py` to `get_db_connection`, `[사례 23: Phase 3 성능·비동기 병렬화·PWA 오프라인 캐싱·Request Storm 차단 & 코어 모듈화 (v1.7.0)]`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._