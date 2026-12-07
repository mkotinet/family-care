import os
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent
env_file = BASE_DIR / ".env"

# .env 파일 로딩 (빈 환경변수 덮어쓰기 보장)
if env_file.exists():
    try:
        from dotenv import load_dotenv
        load_dotenv(env_file, override=True)
    except Exception:
        pass
    for line in env_file.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#") and "=" in line:
            key, val = line.split("=", 1)
            k = key.strip()
            v = val.strip()
            if not os.environ.get(k):
                os.environ[k] = v

# 포트 및 환경 설정
PORT = int(os.getenv("PORT", 8000))
ENV = os.getenv("ENV", "development")

# 공공데이터포털 및 카카오 API 키
DATA_GO_KR_API_KEY = os.getenv("DATA_GO_KR_API_KEY", "").strip()
KAKAO_REST_API_KEY = os.getenv("KAKAO_REST_API_KEY", "").strip()
KAKAO_JS_API_KEY = os.getenv("KAKAO_JS_API_KEY", "").strip()

# 데이터베이스 경로 (도커 볼륨 /app/data 대응, 로컬 폴백)
DEFAULT_DB = str(BASE_DIR / "data" / "family_care.db")
DB_PATH = os.getenv("DB_PATH", DEFAULT_DB)
if not Path(DB_PATH).parent.exists():
    DB_PATH = DEFAULT_DB
    (BASE_DIR / "data").mkdir(parents=True, exist_ok=True)

# 기본 위치 설정 (남양주시 평내동 평내마을유진마젤란21아파트 1306/1307동 실측 정밀 좌표)
DEFAULT_LOCATION = {
    "lat": float(os.getenv("DEFAULT_LAT", 37.643421)),
    "lon": float(os.getenv("DEFAULT_LON", 127.236018)),
    "address": os.getenv("DEFAULT_ADDRESS", "경기도 남양주시 평내로 89 (평내동, 평내마젤란21아파트)"),
    "region_name": "남양주시 평내동",
    "grid_x": 64,
    "grid_y": 128
}

APP_TITLE = "우리가족챙기기"
APP_SUBTITLE = "우리 가족 데일리 라이프 & 건강·생활 비서"
TIMEZONE = "Asia/Seoul"

# Rust 위치 코어(family-loc-core) 내부 연동 계약 설정
INTERNAL_SYNC_SECRET = os.getenv("INTERNAL_SYNC_SECRET", "").strip()
LOC_CORE_URL = os.getenv("LOC_CORE_URL", "http://family-loc-core:8091").strip()
PUBLIC_BASE_URL = os.getenv("PUBLIC_BASE_URL", "https://family.danminlove.com").rstrip("/")
