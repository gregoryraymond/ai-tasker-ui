# AI Tasker UI Helm Chart

This Helm chart deploys the AI Tasker UI application to Kubernetes.

## Prerequisites

- Kubernetes cluster (version 1.19+)
- Helm 3.x
- Container registry with the AI Tasker UI Docker image

## Installing the Chart

To install the chart with the release name `ai-tasker`:

```bash
helm install ai-tasker ./helm/ai-tasker-ui
```

## Uninstalling the Chart

To uninstall/delete the `ai-tasker` deployment:

```bash
helm uninstall ai-tasker
```

## Configuration

The following table lists the configurable parameters of the AI Tasker UI chart and their default values.

| Parameter | Description | Default |
|-----------|-------------|---------|
| `replicaCount` | Number of replicas | `1` |
| `image.repository` | Image repository | `ai-tasker-ui` |
| `image.pullPolicy` | Image pull policy | `IfNotPresent` |
| `image.tag` | Image tag | `"0.1.0"` |
| `serviceAccount.create` | Create a service account | `true` |
| `serviceAccount.name` | Service account name | `""` |
| `service.type` | Kubernetes service type | `ClusterIP` |
| `service.port` | Service port | `80` |
| `service.targetPort` | Service target port | `4000` |
| `ingress.enabled` | Enable ingress | `false` |
| `ingress.className` | Ingress class name | `"nginx"` |
| `ingress.hosts` | Ingress hosts | See values.yaml |
| `ingress.tls` | Ingress TLS configuration | `[]` |
| `resources` | Resource limits and requests | `{}` |
| `autoscaling.enabled` | Enable horizontal pod autoscaling | `false` |
| `autoscaling.minReplicas` | Minimum replicas for HPA | `1` |
| `autoscaling.maxReplicas` | Maximum replicas for HPA | `100` |
| `autoscaling.targetCPUUtilizationPercentage` | Target CPU utilization for HPA | `80` |
| `nodeSelector` | Node selector | `{}` |
| `tolerations` | Tolerations | `[]` |
| `affinity` | Affinity rules | `{}` |
| `env` | Environment variables | See values.yaml |
| `secrets.enabled` | Enable secret creation | `false` |
| `secrets.data` | Secret data | `[]` |
| `persistence.enabled` | Enable persistence | `true` |
| `persistence.size` | Persistent volume size | `10Gi` |
| `persistence.storageClass` | Storage class | `""` |
| `persistence.accessMode` | Access mode | `ReadWriteOnce` |

Specify each parameter using the `--set key=value[,key=value]` argument to `helm install`. For example:

```bash
helm install ai-tasker ./helm/ai-tasker-ui --set image.tag=0.2.0
```

Alternatively, a YAML file that specifies the values for the above parameters can be provided while installing the chart:

```bash
helm install ai-tasker ./helm/ai-tasker-ui -f custom-values.yaml
```

## Building the Docker Image

Before deploying, you need to build and push the Docker image:

```bash
# Build the Docker image
docker build -t ai-tasker-ui:0.1.0 .

# Tag the image for your registry
docker tag ai-tasker-ui:0.1.0 your-registry/ai-tasker-ui:0.1.0

# Push to your registry
docker push your-registry/ai-tasker-ui:0.1.0
```

Update the `image.repository` in values.yaml to point to your registry.

## Accessing the Application

### With Ingress Enabled

After installing with ingress enabled, access the application at the host specified in the ingress configuration.

### With LoadBalancer Service

```bash
kubectl get svc ai-tasker-ui
```

Use the external IP provided to access the application.

### With ClusterIP Service (Development)

```bash
kubectl port-forward svc/ai-tasker-ui 8080:80
```

Access the application at `http://localhost:8080`.

## Persistence

By default, the chart creates a PersistentVolumeClaim to store project data. This ensures data persists across pod restarts.

To disable persistence:

```bash
helm install ai-tasker ./helm/ai-tasker-ui --set persistence.enabled=false
```

## Scaling

You can scale the deployment manually or enable autoscaling.

Manual scaling:

```bash
kubectl scale deployment ai-tasker-ui --replicas=3
```

Enable autoscaling:

```bash
helm install ai-tasker ./helm/ai-tasker-ui --set autoscaling.enabled=true
```

## Health Checks

The application includes health and readiness probes that check the `/api/health` endpoint.

## Troubleshooting

View logs:

```bash
kubectl logs -l app.kubernetes.io/name=ai-tasker-ui
```

Check pod status:

```bash
kubectl get pods -l app.kubernetes.io/name=ai-tasker-ui
```

Describe pod for detailed information:

```bash
kubectl describe pod <pod-name>
```

## Architecture

The AI Tasker UI consists of:
- A Rust backend server (Axum framework) on port 4000
- A Dioxus-based frontend (served by the backend)
- Persistent storage for project data
- REST API for project and session management
- OAuth2 Proxy sidecar for authentication (when enabled)

## OAuth Authentication with Keycloak

The chart supports OAuth2 authentication using OAuth2 Proxy with Keycloak. When enabled, all requests are proxied through OAuth2 Proxy, which handles authentication with Keycloak.

### Quick Setup

1. Deploy Keycloak (or use an existing instance)
2. Create a realm and client in Keycloak (see [docs/OAUTH_SETUP.md](docs/OAUTH_SETUP.md) for detailed instructions)
3. Configure Helm values with Keycloak details
4. Deploy the chart

### Enable OAuth Authentication

Create a custom values file:

```yaml
oauth:
  enabled: true
  keycloak:
    url: "https://keycloak.example.com"
    realm: "ai-tasker"
    clientId: "ai-tasker-ui"
    clientSecret: "your-client-secret"
  cookie:
    secret: "your-32-byte-cookie-secret"

ingress:
  enabled: true
  className: "nginx"
  hosts:
    - host: ai-tasker.example.com
      paths:
        - path: /
          pathType: Prefix
```

Then deploy:

```bash
helm install ai-tasker ./helm/ai-tasker-ui -f custom-values.yaml
```

### OAuth Configuration Parameters

| Parameter | Description | Default |
|-----------|-------------|---------|
| `oauth.enabled` | Enable OAuth2 Proxy sidecar | `true` |
| `oauth.keycloak.url` | Keycloak base URL | `""` |
| `oauth.keycloak.realm` | Keycloak realm name | `""` |
| `oauth.keycloak.clientId` | OAuth client ID | `""` |
| `oauth.keycloak.clientSecret` | OAuth client secret | `""` |
| `oauth.cookie.secret` | Cookie secret (32+ bytes) | `""` |
| `oauth.cookie.expire` | Cookie expiration | `"168h"` |
| `oauth.scope` | OAuth scopes | `"openid profile email"` |

### Headers Passed to Application

When OAuth is enabled, the following headers are passed to the backend:
- `X-Auth-Request-Access-Token`: OAuth access token
- `X-Auth-Request-Email`: User email
- `X-Auth-Request-User`: User ID
- `X-Auth-Request-Preferred-Username`: Username
- `Authorization`: Bearer token (if `passAuthorizationHeader: true`)

### Detailed Documentation

For complete setup instructions, troubleshooting, and security best practices, see [docs/OAUTH_SETUP.md](docs/OAUTH_SETUP.md).

### Example Values File

A complete example values file for Keycloak integration is available at [`values-keycloak-example.yaml`](values-keycloak-example.yaml).
