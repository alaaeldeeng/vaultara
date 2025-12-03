# Kubernetes Integration Guide

This guide explains how to integrate Vaultara as an authentication and authorization backend for Kubernetes clusters.

## Overview

Vaultara can serve as:
1. **Authentication Provider** - Validate user tokens via TokenReview webhook
2. **Authorization Provider** - Make access decisions via SubjectAccessReview webhook
3. **Service Account Manager** - Manage machine-to-machine authentication

## Prerequisites

- Kubernetes 1.20+
- Vaultara server accessible from the Kubernetes API server
- TLS certificates for secure communication

## Authentication Webhook Setup

### 1. Create Webhook Configuration

Create `/etc/kubernetes/auth-webhook-config.yaml`:

```yaml
apiVersion: v1
kind: Config
clusters:
  - name: vaultara
    cluster:
      # Vaultara TokenReview endpoint
      server: https://vaultara.example.com/api/v1/k8s/tokenreview
      # CA certificate to verify Vaultara's TLS
      certificate-authority: /etc/kubernetes/pki/vaultara-ca.crt
      # Or skip verification (not recommended for production)
      # insecure-skip-tls-verify: true
users:
  - name: vaultara-webhook
    user:
      # API key for authentication
      token: vk_live_xxxxxxxxxxxxxxxxxx
contexts:
  - name: webhook
    context:
      cluster: vaultara
      user: vaultara-webhook
current-context: webhook
```

### 2. Configure kube-apiserver

Add the following flags to kube-apiserver:

```bash
--authentication-token-webhook-config-file=/etc/kubernetes/auth-webhook-config.yaml
--authentication-token-webhook-cache-ttl=2m
```

For kubeadm clusters, edit `/etc/kubernetes/manifests/kube-apiserver.yaml`:

```yaml
spec:
  containers:
  - command:
    - kube-apiserver
    - --authentication-token-webhook-config-file=/etc/kubernetes/auth-webhook-config.yaml
    - --authentication-token-webhook-cache-ttl=2m
    # ... other flags
    volumeMounts:
    - mountPath: /etc/kubernetes/auth-webhook-config.yaml
      name: webhook-config
      readOnly: true
    - mountPath: /etc/kubernetes/pki/vaultara-ca.crt
      name: vaultara-ca
      readOnly: true
  volumes:
  - hostPath:
      path: /etc/kubernetes/auth-webhook-config.yaml
      type: File
    name: webhook-config
  - hostPath:
      path: /etc/kubernetes/pki/vaultara-ca.crt
      type: File
    name: vaultara-ca
```

### 3. Using Vaultara Tokens

Users can now authenticate using Vaultara tokens:

```bash
# Get a token from Vaultara
TOKEN=$(curl -X POST https://vaultara.example.com/oauth/token \
  -d "grant_type=password&username=user&password=pass&client_id=k8s-client")

# Use with kubectl
kubectl --token=$TOKEN get pods
```

Or configure kubeconfig:

```yaml
apiVersion: v1
kind: Config
clusters:
- cluster:
    server: https://kubernetes.example.com
    certificate-authority: /path/to/ca.crt
  name: my-cluster
contexts:
- context:
    cluster: my-cluster
    user: vaultara-user
  name: my-context
current-context: my-context
users:
- name: vaultara-user
  user:
    token: <vaultara-access-token>
```

## Authorization Webhook Setup

### 1. Create Authorization Webhook Config

Create `/etc/kubernetes/authz-webhook-config.yaml`:

```yaml
apiVersion: v1
kind: Config
clusters:
  - name: vaultara
    cluster:
      server: https://vaultara.example.com/api/v1/k8s/authorize
      certificate-authority: /etc/kubernetes/pki/vaultara-ca.crt
users:
  - name: vaultara-webhook
    user:
      token: vk_live_xxxxxxxxxxxxxxxxxx
contexts:
  - name: webhook
    context:
      cluster: vaultara
      user: vaultara-webhook
current-context: webhook
```

### 2. Configure kube-apiserver

Add authorization mode and webhook config:

```bash
--authorization-mode=Node,RBAC,Webhook
--authorization-webhook-config-file=/etc/kubernetes/authz-webhook-config.yaml
--authorization-webhook-cache-authorized-ttl=5m
--authorization-webhook-cache-unauthorized-ttl=30s
```

## Example: Complete Setup

Here's a complete example deploying Vaultara in Kubernetes and configuring authentication:

### 1. Deploy Vaultara

```yaml
# vaultara-deployment.yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: vaultara
  namespace: auth-system
spec:
  replicas: 3
  selector:
    matchLabels:
      app: vaultara
  template:
    metadata:
      labels:
        app: vaultara
    spec:
      containers:
      - name: vaultara
        image: rustlanges/vaultara:latest
        ports:
        - containerPort: 8080
        env:
        - name: DATABASE_URL
          valueFrom:
            secretKeyRef:
              name: vaultara-secrets
              key: database-url
        - name: JWT_SECRET
          valueFrom:
            secretKeyRef:
              name: vaultara-secrets
              key: jwt-secret
        resources:
          requests:
            memory: "256Mi"
            cpu: "100m"
          limits:
            memory: "512Mi"
            cpu: "500m"
        livenessProbe:
          httpGet:
            path: /health
            port: 8080
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /health
            port: 8080
          initialDelaySeconds: 5
          periodSeconds: 5
---
apiVersion: v1
kind: Service
metadata:
  name: vaultara
  namespace: auth-system
spec:
  selector:
    app: vaultara
  ports:
  - port: 8080
    targetPort: 8080
  type: ClusterIP
```

### 2. Create Ingress with TLS

```yaml
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: vaultara
  namespace: auth-system
  annotations:
    cert-manager.io/cluster-issuer: letsencrypt-prod
spec:
  ingressClassName: nginx
  tls:
  - hosts:
    - vaultara.example.com
    secretName: vaultara-tls
  rules:
  - host: vaultara.example.com
    http:
      paths:
      - path: /
        pathType: Prefix
        backend:
          service:
            name: vaultara
            port:
              number: 8080
```

### 3. Configure RBAC Mapping

Map Vaultara roles to Kubernetes RBAC:

```yaml
# Create a ClusterRole for developers
apiVersion: rbac.authorization.k8s.io/v1
kind: ClusterRole
metadata:
  name: vaultara-developer
rules:
- apiGroups: [""]
  resources: ["pods", "services", "configmaps"]
  verbs: ["get", "list", "watch"]
- apiGroups: ["apps"]
  resources: ["deployments"]
  verbs: ["get", "list", "watch"]
---
# Bind Vaultara users with 'developer' role
apiVersion: rbac.authorization.k8s.io/v1
kind: ClusterRoleBinding
metadata:
  name: vaultara-developers
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: ClusterRole
  name: vaultara-developer
subjects:
- apiGroup: rbac.authorization.k8s.io
  kind: Group
  name: developer  # Vaultara role maps to K8s group
```

## Using with Service Accounts

For machine-to-machine authentication within the cluster:

### 1. Create Service Account in Vaultara

```bash
curl -X POST https://vaultara.example.com/api/v1/tenants/default/service-accounts \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "ci-pipeline",
    "description": "CI/CD pipeline service account",
    "roles": ["deployer"]
  }'
```

### 2. Use in Kubernetes Jobs

```yaml
apiVersion: batch/v1
kind: Job
metadata:
  name: deploy-job
spec:
  template:
    spec:
      containers:
      - name: deployer
        image: bitnami/kubectl
        env:
        - name: VAULTARA_TOKEN
          valueFrom:
            secretKeyRef:
              name: vaultara-sa-token
              key: token
        command:
        - /bin/sh
        - -c
        - |
          kubectl --token=$VAULTARA_TOKEN apply -f /deploy/
      restartPolicy: Never
```

## Troubleshooting

### Common Issues

1. **TokenReview fails with 401**
   - Check API key is valid
   - Verify webhook endpoint URL
   - Check network connectivity

2. **Tokens not being validated**
   - Ensure webhook config is properly mounted
   - Check kube-apiserver logs
   - Verify TLS certificates

3. **Authorization denied unexpectedly**
   - Check Vaultara permissions
   - Verify role mappings
   - Check webhook cache (try lowering TTL)

### Debugging

Check kube-apiserver logs:
```bash
kubectl logs -n kube-system kube-apiserver-<node>
```

Test webhook directly:
```bash
curl -X POST https://vaultara.example.com/api/v1/k8s/tokenreview \
  -H "Authorization: Bearer $API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "apiVersion": "authentication.k8s.io/v1",
    "kind": "TokenReview",
    "spec": {
      "token": "<user-token>"
    }
  }'
```

## Security Considerations

1. **Always use TLS** - Never configure webhooks without TLS in production
2. **Rotate API keys** - Regularly rotate webhook API keys
3. **Network policies** - Restrict webhook communication to API servers
4. **Audit logging** - Enable audit logging in both Vaultara and Kubernetes
5. **Cache TTL** - Balance security vs performance with appropriate TTL values
