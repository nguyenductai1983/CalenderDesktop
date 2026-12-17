#!/usr/bin/env bash
set -euo pipefail

# Chạy từ thư mục chứa script này (gốc dự án)
cd "$(dirname "$0")"

LATEST_TAG="$(git describe --tags --abbrev=0 2>/dev/null || echo 'chưa có')"
echo "=== Phát hành phiên bản mới (Lịch Việt & Ghi chú) ==="
echo "Tag gần nhất: ${LATEST_TAG}"

INPUT_VER="${1:-}"
if [ -z "$INPUT_VER" ]; then
  read -r -p "Nhập phiên bản mới (ví dụ 0.2.1 hoặc v0.2.1): " INPUT_VER
fi

# Chuẩn hóa bỏ chữ v đầu nếu có
VERSION="${INPUT_VER#v}"
VERSION="${VERSION#V}"

if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Lỗi: Phiên bản không hợp lệ '$INPUT_VER'. Vui lòng nhập dạng X.Y.Z (ví dụ: 0.2.1)."
  exit 1
fi

TAG="v${VERSION}"
COMMIT_MSG="${2:-Release ${TAG}}"

if git rev-parse "$TAG" >/dev/null 2>&1; then
  echo "Lỗi: Tag '${TAG}' đã tồn tại! Hãy chọn số phiên bản lớn hơn."
  exit 1
fi

# Tự đồng bộ số phiên bản vào Cargo.toml, tauri.conf.json và Cargo.lock
if [ -f "Cargo.toml" ]; then
  sed -i -E "0,/^version = \"[0-9]+\.[0-9]+\.[0-9]+\"/s//version = \"${VERSION}\"/" Cargo.toml
fi
if [ -f "apps/desktop/src-tauri/tauri.conf.json" ]; then
  sed -i -E "s/\"version\": \"[0-9]+\.[0-9]+\.[0-9]+\"/\"version\": \"${VERSION}\"/" apps/desktop/src-tauri/tauri.conf.json
fi
if command -v cargo >/dev/null 2>&1; then
  cargo update -w --offline >/dev/null 2>&1 || true
fi

echo ""
echo "-> Đang chuẩn bị phát hành ${TAG} (${COMMIT_MSG})..."
git add .

if ! git diff --cached --quiet; then
  git commit -m "${COMMIT_MSG}"
else
  echo "Không có thay đổi tệp mới để commit, tiếp tục đẩy tag ${TAG}..."
fi

git push
git tag "${TAG}"
git push origin "${TAG}"

echo ""
echo "Hoàn tất phát hành ${TAG}!"
echo "Theo dõi GitHub Actions & Releases tại:"
echo "  https://github.com/nguyenductai1983/CalenderDesktop/actions"
echo "  https://github.com/nguyenductai1983/CalenderDesktop/releases"
