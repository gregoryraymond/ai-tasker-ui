# OAuth2 Proxy with Keycloak Setup Guide

This guide explains how to configure OAuth2 authentication with Keycloak for the AI Tasker UI application.

## Overview

The AI Tasker UI uses OAuth2 Proxy as a sidecar container to handle authentication. All requests are proxied through OAuth2 Proxy, which redirects unauthenticated users to Keycloak for login.

## Architecture

```
User Request → Ingress → OAuth2 Proxy (port 4180) → AI Tasker Server (port 4000)
                     ↓
                Keycloak Authentication
```

## Prerequisites

1. Keycloak server deployed and accessible
2. Kubernetes cluster with ingress controller
3. Helm 3.x installed

## Step 1: Configure Keycloak

### 1.1 Create a Realm

1. Log in to Keycloak Admin Console
2. Click "Add Realm" or select the dropdown and "Create Realm"
3. Enter realm name (e.g., `ai-tasker`)
4. Click "Create"

### 1.2 Create a Client

1. Go to **Clients** in your realm
2. Click **Create**
3. Fill in the following:
   - **Client ID**: `ai-tasker-ui` (or your preferred ID)
   - **Client Protocol**: `openid-connect`
   - **Root URL**: `https://ai-tasker.local` (your application URL)
4. Click **Save**

### 1.3 Configure Client Settings

In the client settings, configure:

**Settings Tab:**
- **Access Type**: `confidential`
- **Valid Redirect URIs**: 
  - `https://ai-tasker.local/*`
  - `http://ai-tasker.local/*` (for testing without HTTPS)
  - `https://ai-tasker.local/oauth2/callback`
- **Web Origins**: 
  - `https://ai-tasker.local`
  - `http://ai-tasker.local`

**Credentials Tab:**
- Click **Regenerate** or copy the **Client Secret**
- Save this secret for Helm configuration

**Advanced Tab:**
- **Fine Grain OpenID Connect Configuration**:
  - **ID Token Signature Algorithm**: `RS256`

### 1.4 Create Roles (Optional)

1. Go to **Roles** in your realm
2. Create roles like:
   - `admin`
   - `user`
   - `readonly`

### 1.5 Create Users

1. Go to **Users**
2. Click **Add User**
3. Enter username, email, and other details
4. Go to **Credentials** tab and set a password
5. Assign roles via **Role Mappings** tab

## Step 2: Generate OAuth2 Proxy Cookie Secret

Generate a secure random string for the cookie secret:

```bash
# Linux/Mac
openssl rand -base64 32

# Windows PowerShell
[Convert]::ToBase64String((1..32 | ForEach-Object { Get-Random -Minimum 48 -Maximum 122 | % {[char]$_} }))
```

Save this output for the `oauth.cookie.secret` value.

## Step 3: Configure Helm Values

Create a `custom-values.yaml` file:

```yaml
oauth:
  enabled: true
  keycloak:
    url: "https://keycloak.example.com"
    realm: "ai-tasker"
    clientId: "ai-tasker-ui"
    clientSecret: "<your-client-secret-from-keycloak>"
  cookie:
    secret: "<your-generated-cookie-secret>"

ingress:
  enabled: true
  className: "nginx"
  hosts:
    - host: ai-tasker.local
      paths:
        - path: /
          pathType: Prefix
  tls:
    - secretName: ai-tasker-tls
      hosts:
        - ai-tasker.local
```

### Using Secrets for Sensitive Data

For production, use Kubernetes secrets instead of plain text values:

```bash
# Create OAuth credentials secret
kubectl create secret generic ai-tasker-ui-oauth \
  --from-literal=client-id=ai-tasker-ui \
  --from-literal=client-secret=<your-client-secret>

# Create cookie secret
kubectl create secret generic ai-tasker-ui-cookie \
  --from-literal=cookie-secret=<your-generated-cookie-secret>
```

Then reference them in your values:

```yaml
oauth:
  enabled: true
  keycloak:
    url: "https://keycloak.example.com"
    realm: "ai-tasker"
    clientId: "ai-tasker-ui"
  cookie:
    secretFromSecret:
      name: "ai-tasker-ui-cookie"
      key: "cookie-secret"
```

## Step 4: Deploy the Application

```bash
# Install with custom values
helm install ai-tasker ./helm/ai-tasker-ui -f custom-values.yaml

# Verify deployment
kubectl get pods -l app.kubernetes.io/name=ai-tasker-ui

# Check OAuth proxy logs
kubectl logs -l app.kubernetes.io/name=ai-tasker-ui -c oauth-proxy -f
```

## Step 5: Access the Application

1. Open your browser and navigate to `https://ai-tasker.local`
2. You should be redirected to the Keycloak login page
3. Enter your Keycloak credentials
4. After successful authentication, you'll be redirected back to the application

## Configuration Reference

### OAuth2 Proxy Parameters

| Parameter | Description | Default |
|-----------|-------------|---------|
| `oauth.enabled` | Enable OAuth2 Proxy sidecar | `true` |
| `oauth.keycloak.url` | Keycloak base URL | Required |
| `oauth.keycloak.realm` | Keycloak realm name | Required |
| `oauth.keycloak.clientId` | OAuth client ID | Required |
| `oauth.keycloak.clientSecret` | OAuth client secret | Required |
| `oauth.cookie.secret` | Cookie secret (32+ bytes) | Required |
| `oauth.cookie.expire` | Cookie expiration time | `168h` (7 days) |
| `oauth.cookie.refresh` | Cookie refresh interval | `1h` |
| `oauth.scope` | OAuth scopes | `openid profile email` |
| `oauth.passAccessToken` | Pass access token to backend | `true` |
| `oauth.passUserHeaders` | Pass user headers to backend | `true` |

### Headers Passed to Backend

When enabled, OAuth2 Proxy passes the following headers to the AI Tasker server:

- `X-Auth-Request-Access-Token`: OAuth access token
- `X-Auth-Request-Email`: User email
- `X-Auth-Request-User`: User ID
- `X-Auth-Request-Preferred-Username`: Username
- `X-Auth-Request-Groups`: User groups/roles

Your application can use these headers for authorization.

## Troubleshooting

### Issue: "Invalid redirect_uri" error

**Solution**: Ensure the redirect URL in Keycloak matches exactly:
```
https://ai-tasker.local/oauth2/callback
```

### Issue: "Cookie secret is too short" error

**Solution**: Generate a longer secret using the openssl command above (minimum 32 bytes).

### Issue: Application returns 403 Forbidden

**Solution**: Check OAuth2 Proxy logs:
```bash
kubectl logs -l app.kubernetes.io/name=ai-tasker-ui -c oauth-proxy
```

### Issue: Infinite redirect loop

**Solution**: 
1. Verify `ingress.hosts[0].host` matches your actual hostname
2. Check that the redirect URL in Keycloak matches the ingress host
3. Ensure `oauth.upstreamUrl` points to `http://localhost:4000`

### Issue: CORS errors in browser

**Solution**: Add CORS headers in your ingress annotations:
```yaml
ingress:
  annotations:
    nginx.ingress.kubernetes.io/cors-allow-origin: "*"
    nginx.ingress.kubernetes.io/cors-allow-methods: "GET, POST, PUT, DELETE, OPTIONS"
```

## Security Best Practices

1. **Always use HTTPS in production**: Enable TLS on your ingress
2. **Rotate secrets regularly**: Update client secrets and cookie secrets periodically
3. **Use strong passwords**: Ensure Keycloak users have strong passwords
4. **Limit cookie scope**: Set `cookie.sameSite` to `strict` or `lax`
5. **Enable security headers**: Configure CSP, X-Frame-Options, etc.
6. **Monitor logs**: Regularly check OAuth2 Proxy and Keycloak logs for suspicious activity
7. **Use role-based access**: Configure roles in Keycloak and enforce them in your application

## Testing Without Keycloak

For development, you can disable OAuth:

```yaml
oauth:
  enabled: false
```

And update the service target port:

```yaml
service:
  targetPort: http
```

Then redeploy:

```bash
helm upgrade ai-tasker ./helm/ai-tasker-ui -f custom-values.yaml
```

## Additional Resources

- [OAuth2 Proxy Documentation](https://oauth2-proxy.github.io/oauth2-proxy/)
- [Keycloak Documentation](https://www.keycloak.org/documentation)
- [Helm Chart Documentation](./README.md)
