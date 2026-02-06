# Kubernetes Cluster Setup and Check Script

This script checks if your Kubernetes cluster is properly configured for deploying the AI Tasker UI and can optionally install k3s if needed.

## Why k3s?

[k3s](https://k3s.io/) is a lightweight, fully compliant Kubernetes distribution that is perfect for:
- Development and testing environments
- Edge computing and IoT devices
- CI/CD pipelines
- Resource-constrained environments

It's widely used in the industry and maintained by SUSE Rancher.

## Quick Start

### Check Your Current Setup

```bash
./scripts/check-cluster.sh
```

### Auto-Install k3s (if needed)

```bash
AUTO_INSTALL=true ./scripts/check-cluster.sh
```

## What the Script Checks

The script verifies the following components:

1. **kubectl Installation**: Checks if kubectl is installed and displays the version
2. **Cluster Connection**: Verifies you can connect to a Kubernetes cluster
3. **Cluster Health**: Checks if all nodes are in Ready state
4. **Storage Classes**: Verifies at least one storage class exists (required for persistence)
5. **Ingress Controller**: Checks for an ingress controller (recommended for external access)

## Usage

```bash
# Basic check
./scripts/check-cluster.sh

# Auto-install missing components
AUTO_INSTALL=true ./scripts/check-cluster.sh

# Specify k3s version
K3S_VERSION=v1.30.0+k3s1 ./scripts/check-cluster.sh

# Show help (if implemented)
./scripts/check-cluster.sh --help
```

## Manual Installation

### Install kubectl

```bash
# Download latest stable release
curl -LO "https://dl.k8s.io/release/$(curl -L -s https://dl.k8s.io/release/stable.txt)/bin/linux/amd64/kubectl"

# Make executable
chmod +x kubectl

# Install to system path
sudo install -o root -g root -m 0755 kubectl /usr/local/bin/kubectl

# Verify
kubectl version --client
```

### Install k3s

```bash
# Install latest version
curl -sfL https://get.k3s.io | sh -

# Install specific version
curl -sfL https://get.k3s.io | K3S_VERSION=v1.31.1+k3s1 sh -

# Wait for cluster to be ready
sudo k3s kubectl get nodes
```

### Configure kubectl for k3s

If you installed k3s, kubectl config is automatically set up. To verify:

```bash
# Check context
kubectl config current-context

# View config
kubectl config view
```

## Troubleshooting

### Issue: "Cannot connect to Kubernetes cluster"

**Cause**: No cluster running or kubectl not configured

**Solution**:
```bash
# Check if k3s is running
sudo systemctl status k3s

# If not running, start it
sudo systemctl start k3s

# Or install k3s
curl -sfL https://get.k3s.io | sh -
```

### Issue: "No storage classes found"

**Cause**: No storage provisioner configured

**Solution**:

**For k3s** (default includes Local Path provisioner):
```bash
# Check storage classes
kubectl get storageclass

# If missing, k3s should have installed it automatically
# Restart k3s if needed
sudo systemctl restart k3s
```

**For other clusters**:
```bash
# Install a storage provisioner like Longhorn
kubectl apply -f https://raw.githubusercontent.com/longhorn/longhorn/v1.7.2/deploy/longhorn.yaml
```

### Issue: "No ingress controller found"

**Cause**: No ingress controller installed

**Solution**:

**For k3s** (Traefik is included by default):
```bash
# Check ingress classes
kubectl get ingressclass

# If missing, check Traefik
kubectl get pods -n kube-system | grep traefik
```

**For NGINX ingress (recommended)**:
```bash
kubectl apply -f https://raw.githubusercontent.com/kubernetes/ingress-nginx/controller-v1.12.0-beta.0/deploy/static/provider/cloud/deploy.yaml
```

### Issue: "Permission denied"

**Cause**: Script needs execute permissions

**Solution**:
```bash
chmod +x scripts/check-cluster.sh
```

### Issue: k3s won't start

**Cause**: Port conflicts or resource issues

**Solution**:
```bash
# Check k3s logs
sudo journalctl -u k3s -n 50

# Check for port conflicts
sudo netstat -tlnp | grep 6443

# Uninstall and reinstall k3s
/usr/local/bin/k3s-uninstall.sh
curl -sfL https://get.k3s.io | sh -
```

## k3s Management

### Start/Stop/Restart

```bash
# Start
sudo systemctl start k3s

# Stop
sudo systemctl stop k3s

# Restart
sudo systemctl restart k3s

# Check status
sudo systemctl status k3s
```

### View Logs

```bash
# All logs
sudo journalctl -u k3s -f

# Last 100 lines
sudo journalctl -u k3s -n 100

# Since boot
sudo journalctl -u k3s -b
```

### Uninstall k3s

```bash
# Run uninstall script
/usr/local/bin/k3s-uninstall.sh

# Or manually
sudo systemctl stop k3s
sudo systemctl disable k3s
sudo rm -rf /etc/rancher/k3s
sudo rm -rf /var/lib/rancher/k3s
sudo rm /usr/local/bin/k3s
```

## Testing Your Cluster

After the script reports success, verify with:

```bash
# Check nodes
kubectl get nodes

# Check all pods
kubectl get pods -A

# Check storage
kubectl get storageclass

# Check ingress
kubectl get ingressclass

# Deploy a test pod
kubectl run test-pod --image=nginx --restart=Never
kubectl get pod test-pod
kubectl delete pod test-pod
```

## Alternative Tools

### k3d (k3s in Docker)

If you prefer running k3s in Docker:

```bash
# Install k3d
curl -s https://raw.githubusercontent.com/k3d-io/k3d/main/install.sh | bash

# Create a cluster
k3d cluster create mycluster

# Check cluster
k3d cluster list

# Delete cluster
k3d cluster delete mycluster
```

### Minikube

```bash
# Install minikube
curl -LO https://storage.googleapis.com/minikube/releases/latest/minikube-linux-amd64
sudo install minikube-linux-amd64 /usr/local/bin/minikube

# Start cluster
minikube start

# Check status
minikube status
```

### kind (Kubernetes in Docker)

```bash
# Install kind
go install sigs.k8s.io/kind@latest

# Create cluster
kind create cluster

# Check clusters
kind get clusters
```

## Production Considerations

For production deployments, consider:

1. **High Availability**: Use a multi-node cluster (k3s supports HA)
2. **Load Balancing**: Use external load balancer for ingress
3. **Backup**: Set up etcd backup (k3s supports SQLite and etcd)
4. **Monitoring**: Install Prometheus and Grafana
5. **Security**: Enable RBAC, network policies, and pod security policies

## Next Steps

Once your cluster is ready:

1. Install Helm (if not already installed):
   ```bash
   curl https://raw.githubusercontent.com/helm/helm/main/scripts/get-helm-3 | bash
   ```

2. Build and push the Docker image:
   ```bash
   docker build -t ai-tasker-ui:0.1.0 .
   ```

3. Deploy AI Tasker UI:
   ```bash
   helm install ai-tasker ./helm/ai-tasker-ui
   ```

4. Set up OAuth with Keycloak (see [docs/OAUTH_SETUP.md](../helm/ai-tasker-ui/docs/OAUTH_SETUP.md))

## Additional Resources

- [k3s Documentation](https://docs.k3s.io/)
- [Kubernetes Documentation](https://kubernetes.io/docs/)
- [kubectl Cheat Sheet](https://kubernetes.io/docs/reference/kubectl/cheatsheet/)
- [Helm Documentation](https://helm.sh/docs/)
