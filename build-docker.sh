#!/bin/bash

set -e

VERSION=${1:-0.1.0}
REGISTRY=${2:-ai-tasker-ui}

echo "Building AI Tasker UI Docker image..."
echo "Version: $VERSION"
echo "Registry: $REGISTRY"

docker build -t $REGISTRY:$VERSION .
docker tag $REGISTRY:$VERSION $REGISTRY:latest

echo "Build complete!"
echo "To push to registry, run:"
echo "  docker push $REGISTRY:$VERSION"
echo "  docker push $REGISTRY:latest"
