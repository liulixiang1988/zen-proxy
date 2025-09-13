#!/bin/bash

# Docker Hub推送脚本
# 使用方法: ./push-to-dockerhub.sh [version]

set -e

# 默认值
VERSION=${1:-latest}
USERNAME="liulixiang1988"
REPO_NAME="zen-proxy"

# 镜像名称
IMAGE_NAME="$USERNAME/$REPO_NAME"

echo "🚀 开始构建和推送Docker镜像..."
echo "📦 镜像名称: $IMAGE_NAME:$VERSION"

# 检查是否已登录Docker Hub
if ! docker info | grep -q "Username:"; then
    echo "❌ 请先登录Docker Hub:"
    echo "   docker login"
    exit 1
fi

# 构建镜像
echo "🔨 构建Docker镜像..."
docker build -t "$IMAGE_NAME:$VERSION" .

# 推送镜像
echo "📤 推送镜像到Docker Hub..."
docker push "$IMAGE_NAME:$VERSION"

# 如果版本不是latest，也推送latest标签
if [ "$VERSION" != "latest" ]; then
    echo "📤 推送latest标签..."
    docker tag "$IMAGE_NAME:$VERSION" "$IMAGE_NAME:latest"
    docker push "$IMAGE_NAME:latest"
fi

echo "✅ 推送完成!"
echo "🌐 查看镜像: https://hub.docker.com/r/$USERNAME/$REPO_NAME"
echo ""
echo "📋 使用示例:"
echo "   docker run -p 3000:3000 $IMAGE_NAME:$VERSION"
echo "   docker pull $IMAGE_NAME:$VERSION"
