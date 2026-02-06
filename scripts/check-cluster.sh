#!/bin/bash

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

K3S_VERSION="${K3S_VERSION:-v1.31.1+k3s1}"
AUTO_INSTALL="${AUTO_INSTALL:-false}"

print_header() {
    echo -e "${BLUE}============================================${NC}"
    echo -e "${BLUE}$1${NC}"
    echo -e "${BLUE}============================================${NC}"
}

print_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

print_error() {
    echo -e "${RED}✗ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}⚠ $1${NC}"
}

print_info() {
    echo -e "${BLUE}ℹ $1${NC}"
}

check_command() {
    if command -v "$1" &> /dev/null; then
        return 0
    else
        return 1
    fi
}

check_kubectl() {
    print_header "Checking kubectl"
    
    if check_command kubectl; then
        KUBECTL_VERSION=$(kubectl version --client 2>/dev/null | grep -oP 'GitVersion:"\K[^"]+' || echo "unknown")
        print_success "kubectl is installed (version: $KUBECTL_VERSION)"
        return 0
    else
        print_error "kubectl is not installed"
        return 1
    fi
}

check_cluster_connection() {
    print_header "Checking Kubernetes Cluster Connection"
    
    if ! kubectl cluster-info &> /dev/null; then
        print_error "Cannot connect to Kubernetes cluster"
        print_info "Run: kubectl cluster-info to see the error details"
        return 1
    fi
    
    print_success "Connected to Kubernetes cluster"
    
    print_info "Cluster info:"
    kubectl cluster-info | head -n 2
    
    print_info "Cluster version:"
    kubectl version --short 2>/dev/null | grep -E "(Server|kubernetes)"
    
    return 0
}

check_cluster_health() {
    print_header "Checking Cluster Health"
    
    local nodes_ready=$(kubectl get nodes -o jsonpath='{.items[*].status.conditions[?(@.type=="Ready")].status}' 2>/dev/null | tr ' ' '\n' | grep -c "True" || echo "0")
    local nodes_total=$(kubectl get nodes --no-headers 2>/dev/null | wc -l)
    
    if [ "$nodes_total" -eq 0 ]; then
        print_error "No nodes found in cluster"
        return 1
    fi
    
    if [ "$nodes_ready" -eq "$nodes_total" ]; then
        print_success "All $nodes_total node(s) are Ready"
    else
        print_warning "Only $nodes_ready of $nodes_total node(s) are Ready"
    fi
    
    print_info "Node status:"
    kubectl get nodes
    
    return 0
}

check_storage_class() {
    print_header "Checking Storage Classes"
    
    local storage_classes=$(kubectl get storageclass --no-headers 2>/dev/null | wc -l)
    
    if [ "$storage_classes" -eq 0 ]; then
        print_error "No storage classes found"
        print_info "AI Tasker UI requires persistent storage"
        return 1
    fi
    
    print_success "Found $storage_classes storage class(es)"
    print_info "Storage classes:"
    kubectl get storageclass
    
    return 0
}

check_ingress_controller() {
    print_header "Checking Ingress Controller"
    
    local ingress_class=$(kubectl get ingressclass --no-headers 2>/dev/null | awk '{print $1}')
    
    if [ -z "$ingress_class" ]; then
        print_warning "No ingress controller found"
        print_info "For external access, install an ingress controller like NGINX"
        print_info "  k3s: kubectl apply -f https://raw.githubusercontent.com/kubernetes/ingress-nginx/controller-v1.12.0-beta.0/deploy/static/provider/cloud/deploy.yaml"
        return 1
    fi
    
    print_success "Found ingress controller: $ingress_class"
    print_info "Ingress classes:"
    kubectl get ingressclass
    
    return 0
}

install_k3s() {
    print_header "Installing k3s"
    
    print_warning "This will install k3s (Lightweight Kubernetes) on your system"
    print_warning "Requires sudo/root privileges"
    read -p "Continue? (y/N): " -n 1 -r
    echo
    
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        print_info "Installation cancelled"
        return 1
    fi
    
    print_info "Downloading and installing k3s $K3S_VERSION..."
    
    curl -sfL https://get.k3s.io | K3S_VERSION=$K3S_VERSION sh -
    
    if [ $? -eq 0 ]; then
        print_success "k3s installed successfully"
        print_info "Waiting for k3s to start..."
        sleep 5
        
        if kubectl get nodes &> /dev/null; then
            print_success "Cluster is ready!"
            print_info "k3s is running as a systemd service"
            print_info "  Start: sudo systemctl start k3s"
            print_info "  Stop: sudo systemctl stop k3s"
            print_info "  Status: sudo systemctl status k3s"
            print_info "  Logs: sudo journalctl -u k3s -f"
            return 0
        else
            print_error "k3s installed but cluster not ready"
            return 1
        fi
    else
        print_error "Failed to install k3s"
        return 1
    fi
}

install_kubectl() {
    print_header "Installing kubectl"
    
    print_info "Downloading kubectl..."
    curl -LO "https://dl.k8s.io/release/$(curl -L -s https://dl.k8s.io/release/stable.txt)/bin/linux/amd64/kubectl"
    
    if [ $? -ne 0 ]; then
        print_error "Failed to download kubectl"
        return 1
    fi
    
    chmod +x kubectl
    sudo mv kubectl /usr/local/bin/
    
    print_success "kubectl installed successfully"
    print_info "Version: $(kubectl version --client --short 2>/dev/null | cut -d: -f2)"
    return 0
}

main() {
    print_header "Kubernetes Cluster Check - AI Tasker UI"
    echo ""
    
    local kubectl_ok=false
    local cluster_ok=false
    local health_ok=false
    local storage_ok=false
    local ingress_ok=false
    
    if check_kubectl; then
        kubectl_ok=true
    fi
    
    if [ "$kubectl_ok" = true ]; then
        if check_cluster_connection; then
            cluster_ok=true
        fi
    fi
    
    if [ "$cluster_ok" = true ]; then
        if check_cluster_health; then
            health_ok=true
        fi
        if check_storage_class; then
            storage_ok=true
        fi
        if check_ingress_controller; then
            ingress_ok=true
        fi
    fi
    
    echo ""
    print_header "Summary"
    
    echo -e "kubectl installed:        $([ "$kubectl_ok" = true ] && echo -e "${GREEN}YES${NC}" || echo -e "${RED}NO${NC}")"
    echo -e "Cluster connected:       $([ "$cluster_ok" = true ] && echo -e "${GREEN}YES${NC}" || echo -e "${RED}NO${NC}")"
    echo -e "Cluster healthy:         $([ "$health_ok" = true ] && echo -e "${GREEN}YES${NC}" || echo -e "${RED}NO${NC}")"
    echo -e "Storage classes:         $([ "$storage_ok" = true ] && echo -e "${GREEN}YES${NC}" || echo -e "${YELLOW}NO${NC}")"
    echo -e "Ingress controller:      $([ "$ingress_ok" = true ] && echo -e "${GREEN}YES${NC}" || echo -e "${YELLOW}NO${NC}")"
    
    echo ""
    
    if [ "$kubectl_ok" = true ] && [ "$cluster_ok" = true ] && [ "$health_ok" = true ]; then
        print_success "Your Kubernetes cluster is ready for AI Tasker UI deployment!"
        print_info "Deploy with: helm install ai-tasker ./helm/ai-tasker-ui"
        
        if [ "$storage_ok" = false ]; then
            print_warning "Warning: No storage classes found. Persistence will not work."
            print_info "Set persistence.enabled=false in values.yaml or install a storage class"
        fi
        
        if [ "$ingress_ok" = false ]; then
            print_warning "Warning: No ingress controller found. External access requires manual port-forwarding."
            print_info "Install an ingress controller or use: kubectl port-forward svc/ai-tasker-ui 8080:80"
        fi
        
        return 0
    fi
    
    print_error "Your cluster is not ready for deployment"
    echo ""
    print_info "To fix these issues, you can:"
    
    if [ "$kubectl_ok" = false ]; then
        echo "  1. Install kubectl:"
        echo "     curl -LO https://dl.k8s.io/release/\$(curl -L -s https://dl.k8s.io/release/stable.txt)/bin/linux/amd64/kubectl"
        echo "     sudo install -o root -g root -m 0755 kubectl /usr/local/bin/kubectl"
        echo ""
    fi
    
    if [ "$cluster_ok" = false ]; then
        echo "  2. Install a Kubernetes cluster (k3s recommended):"
        echo "     curl -sfL https://get.k3s.io | sh -"
        echo ""
    fi
    
    if [ "$AUTO_INSTALL" = "true" ] && [ "$kubectl_ok" = false ]; then
        install_kubectl
    fi
    
    if [ "$AUTO_INSTALL" = "true" ] && [ "$cluster_ok" = false ]; then
        install_k3s
    fi
    
    if [ "$AUTO_INSTALL" != "true" ]; then
        echo ""
        print_info "For automatic installation, run:"
        echo "  AUTO_INSTALL=true ./scripts/check-cluster.sh"
    fi
    
    return 1
}

main "$@"
