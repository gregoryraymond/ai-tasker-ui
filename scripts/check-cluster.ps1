# Kubernetes Cluster Check Script for Windows PowerShell

Write-Host "============================================" -ForegroundColor Cyan
Write-Host "Kubernetes Cluster Check - AI Tasker UI" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
Write-Host ""

$ErrorActionPreference = "Stop"

function Check-Command {
    param([string]$Command)
    return [bool](Get-Command $Command -ErrorAction SilentlyContinue)
}

function Check-Kubectl {
    Write-Host "Checking kubectl..." -ForegroundColor Cyan
    
    if (Check-Command kubectl) {
        try {
            $version = kubectl version --client 2>$null | Select-String "GitVersion" | ForEach-Object { $_ -replace '.*GitVersion:"([^"]+)".*', '$1' }
            Write-Host "✓ kubectl is installed (version: $version)" -ForegroundColor Green
            return $true
        } catch {
            Write-Host "✗ kubectl is installed but encountered an error" -ForegroundColor Red
            return $false
        }
    } else {
        Write-Host "✗ kubectl is not installed" -ForegroundColor Red
        return $false
    }
}

function Check-ClusterConnection {
    Write-Host "Checking Kubernetes Cluster Connection..." -ForegroundColor Cyan
    
    try {
        $clusterInfo = kubectl cluster-info 2>$null
        Write-Host "✓ Connected to Kubernetes cluster" -ForegroundColor Green
        Write-Host "Cluster info:" -ForegroundColor Blue
        $clusterInfo | Select-Object -First 2 | ForEach-Object { Write-Host "  $_" -ForegroundColor Blue }
        return $true
    } catch {
        Write-Host "✗ Cannot connect to Kubernetes cluster" -ForegroundColor Red
        Write-Host "  Run: kubectl cluster-info to see error details" -ForegroundColor Blue
        return $false
    }
}

function Check-ClusterHealth {
    Write-Host "Checking Cluster Health..." -ForegroundColor Cyan
    
    try {
        $nodes = kubectl get nodes 2>$null
        if ($nodes -match "No resources found") {
            Write-Host "✗ No nodes found in cluster" -ForegroundColor Red
            return $false
        }
        
        Write-Host "✓ Found nodes in cluster" -ForegroundColor Green
        Write-Host "Node status:" -ForegroundColor Blue
        kubectl get nodes 2>$null | ForEach-Object { Write-Host "  $_" -ForegroundColor Blue }
        return $true
    } catch {
        Write-Host "✗ Error checking cluster health" -ForegroundColor Red
        return $false
    }
}

function Check-StorageClass {
    Write-Host "Checking Storage Classes..." -ForegroundColor Cyan
    
    try {
        $storageClasses = kubectl get storageclass 2>$null
        if ($storageClasses -match "No resources found") {
            Write-Host "✗ No storage classes found" -ForegroundColor Red
            Write-Host "  AI Tasker UI requires persistent storage" -ForegroundColor Blue
            return $false
        }
        
        Write-Host "✓ Found storage classes" -ForegroundColor Green
        Write-Host "Storage classes:" -ForegroundColor Blue
        kubectl get storageclass 2>$null | ForEach-Object { Write-Host "  $_" -ForegroundColor Blue }
        return $true
    } catch {
        Write-Host "✗ Error checking storage classes" -ForegroundColor Red
        return $false
    }
}

function Check-IngressController {
    Write-Host "Checking Ingress Controller..." -ForegroundColor Cyan
    
    try {
        $ingressClass = kubectl get ingressclass 2>$null
        if ($ingressClass -match "No resources found") {
            Write-Host "⚠ No ingress controller found" -ForegroundColor Yellow
            Write-Host "  For external access, install an ingress controller like NGINX" -ForegroundColor Blue
            return $false
        }
        
        Write-Host "✓ Found ingress controller" -ForegroundColor Green
        Write-Host "Ingress classes:" -ForegroundColor Blue
        kubectl get ingressclass 2>$null | ForEach-Object { Write-Host "  $_" -ForegroundColor Blue }
        return $true
    } catch {
        Write-Host "✗ Error checking ingress controller" -ForegroundColor Red
        return $false
    }
}

$kubectlOk = Check-Kubectl
$clusterOk = $false
$healthOk = $false
$storageOk = $false
$ingressOk = $false

if ($kubectlOk) {
    $clusterOk = Check-ClusterConnection
}

if ($clusterOk) {
    $healthOk = Check-ClusterHealth
    $storageOk = Check-StorageClass
    $ingressOk = Check-IngressController
}

Write-Host ""
Write-Host "============================================" -ForegroundColor Cyan
Write-Host "Summary" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "kubectl installed:        $(if ($kubectlOk) { 'YES' -ForegroundColor Green } else { 'NO' -ForegroundColor Red })"
Write-Host "Cluster connected:       $(if ($clusterOk) { 'YES' -ForegroundColor Green } else { 'NO' -ForegroundColor Red })"
Write-Host "Cluster healthy:         $(if ($healthOk) { 'YES' -ForegroundColor Green } else { 'NO' -ForegroundColor Red })"
Write-Host "Storage classes:         $(if ($storageOk) { 'YES' -ForegroundColor Green } else { 'NO' -ForegroundColor Yellow })"
Write-Host "Ingress controller:      $(if ($ingressOk) { 'YES' -ForegroundColor Green } else { 'NO' -ForegroundColor Yellow })"
Write-Host ""

if ($kubectlOk -and $clusterOk -and $healthOk) {
    Write-Host "✓ Your Kubernetes cluster is ready for AI Tasker UI deployment!" -ForegroundColor Green
    Write-Host "  Deploy with: helm install ai-tasker ./helm/ai-tasker-ui" -ForegroundColor Blue
    
    if (-not $storageOk) {
        Write-Host "  Warning: No storage classes found. Persistence will not work." -ForegroundColor Yellow
        Write-Host "  Set persistence.enabled=false in values.yaml or install a storage class" -ForegroundColor Blue
    }
    
    if (-not $ingressOk) {
        Write-Host "  Warning: No ingress controller found. External access requires manual port-forwarding." -ForegroundColor Yellow
        Write-Host "  Install an ingress controller or use: kubectl port-forward svc/ai-tasker-ui 8080:80" -ForegroundColor Blue
    }
    
    exit 0
} else {
    Write-Host "✗ Your cluster is not ready for deployment" -ForegroundColor Red
    Write-Host ""
    Write-Host "To fix these issues:" -ForegroundColor Blue
    
    if (-not $kubectlOk) {
        Write-Host "  1. Install kubectl:" -ForegroundColor Blue
        Write-Host "     Download from: https://kubernetes.io/docs/tasks/tools/" -ForegroundColor Gray
    }
    
    if (-not $clusterOk) {
        Write-Host "  2. Connect to or create a Kubernetes cluster:" -ForegroundColor Blue
        Write-Host "     - Docker Desktop (Windows): Enable Kubernetes in settings" -ForegroundColor Gray
        Write-Host "     - Minikube: https://minikube.sigs.k8s.io/docs/start/" -ForegroundColor Gray
        Write-Host "     - Kind: https://kind.sigs.k8s.io/docs/user/quick-start/" -ForegroundColor Gray
        Write-Host "     - k3d: https://k3d.io/v5.6.3/usage/quickstart/" -ForegroundColor Gray
    }
    
    exit 1
}
