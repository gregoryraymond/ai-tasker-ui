## 1. Architecture Design

```mermaid
graph TD
    A[User Browser] --> B[Dioxus Frontend WASM]
    B --> C[Axum Backend Service]
    C --> D[PostgreSQL Database]
    C --> E[MinIO Object Storage]
    C --> F[Kubernetes API]
    F --> G[Task Runner Jobs]
    
    subgraph "Kubernetes Cluster"
        C
        D
        E
        F
        G
    end
    
    subgraph "External Services"
        H[Container Registry]
    end
    
    G --> H
```

## 2. Technology Description

- **Frontend**: Dioxus (WASM) with TailwindCSS
- **Backend**: Rust (Axum framework) + SQLx (PostgreSQL)
- **Database**: PostgreSQL (self-hosted in Kubernetes)
- **Storage**: MinIO (S3-compatible, self-hosted in Kubernetes)
- **Container Runtime**: Kubernetes Jobs/Pods
- **Development**: k3d for local Kubernetes development
- **Deployment**: Kubernetes manifests and Helm charts

## 3. Route Definitions

| Route | Purpose |
|-------|---------|
| / | Dashboard - Main landing page with task overview |
| /login | Authentication page |
| /tasks/new | Task submission form |
| /tasks/:id | Task monitoring and details |
| /tasks/:id/logs | Real-time log streaming |
| /results | Completed tasks and results |
| /api-keys | API key management |
| /admin | Admin panel (admin users only) |
| /admin/users | User management |
| /admin/cluster | Cluster configuration and status |

## 4. API Definitions

### 4.1 Authentication APIs

```
POST /api/auth/login
```

Request:
| Param Name | Param Type | isRequired | Description |
|------------|------------|------------|-------------|
| email | string | true | User email address |
| password | string | true | User password |

Response:
| Param Name | Param Type | Description |
|------------|------------|-------------|
| token | string | JWT authentication token |
| user_id | string | User identifier |
| role | string | User role (user/admin) |

### 4.2 Task Management APIs

```
POST /api/tasks
```

Request:
| Param Name | Param Type | isRequired | Description |
|------------|------------|------------|-------------|
| name | string | true | Task name |
| image | string | true | Container image to run |
| command | array | false | Command override |
| cpu_request | string | false | CPU request (e.g., "500m") |
| memory_request | string | false | Memory request (e.g., "1Gi") |
| gpu_count | integer | false | Number of GPUs requested |
| env_vars | object | false | Environment variables |

```
GET /api/tasks/:id/logs
```

Response: Server-sent events stream of log lines

```
GET /api/tasks/:id/results
```

Response: List of result files with download URLs

## 5. Server Architecture

```mermaid
graph TD
    A[HTTP Router] --> B[Auth Middleware]
    B --> C[Task Controller]
    B --> D[User Controller]
    B --> E[Admin Controller]
    
    C --> F[Task Service]
    D --> G[User Service]
    E --> H[Cluster Service]
    
    F --> I[Kubernetes Client]
    F --> J[Database Repository]
    G --> J
    H --> I
    H --> K[MinIO Client]
    
    subgraph "Backend Service"
        A
        B
        C
        D
        E
        F
        G
        H
        I
        J
        K
    end
```

## 6. Data Model

### 6.1 Entity Relationships

```mermaid
erDiagram
    USER ||--o{ TASK : creates
    USER ||--o{ API_KEY : owns
    TASK ||--o{ TASK_LOG : generates
    TASK ||--o{ TASK_RESULT : produces
    
    USER {
        uuid id PK
        string email UK
        string password_hash
        string name
        string role
        timestamp created_at
        timestamp updated_at
    }
    
    TASK {
        uuid id PK
        uuid user_id FK
        string name
        string image
        json command
        string status
        string cpu_request
        string memory_request
        integer gpu_count
        json env_vars
        string kubernetes_job_name
        timestamp created_at
        timestamp started_at
        timestamp completed_at
    }
    
    TASK_LOG {
        uuid id PK
        uuid task_id FK
        string log_line
        timestamp timestamp
    }
    
    TASK_RESULT {
        uuid id PK
        uuid task_id FK
        string file_name
        string file_path
        integer file_size
        timestamp created_at
    }
    
    API_KEY {
        uuid id PK
        uuid user_id FK
        string key_hash
        string name
        timestamp last_used
        timestamp created_at
        timestamp expires_at
    }
```

### 6.2 Database Schema

**Users Table**
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    name VARCHAR(100) NOT NULL,
    role VARCHAR(20) DEFAULT 'user' CHECK (role IN ('user', 'admin')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_role ON users(role);
```

**Tasks Table**
```sql
CREATE TABLE tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    name VARCHAR(255) NOT NULL,
    image VARCHAR(500) NOT NULL,
    command JSONB,
    status VARCHAR(50) DEFAULT 'pending',
    cpu_request VARCHAR(20),
    memory_request VARCHAR(20),
    gpu_count INTEGER DEFAULT 0,
    env_vars JSONB,
    kubernetes_job_name VARCHAR(255) UNIQUE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    started_at TIMESTAMP WITH TIME ZONE,
    completed_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX idx_tasks_user_id ON tasks(user_id);
CREATE INDEX idx_tasks_status ON tasks(status);
CREATE INDEX idx_tasks_created_at ON tasks(created_at DESC);
```

**Task Logs Table**
```sql
CREATE TABLE task_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    task_id UUID NOT NULL REFERENCES tasks(id),
    log_line TEXT NOT NULL,
    timestamp TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX idx_task_logs_task_id ON task_logs(task_id);
CREATE INDEX idx_task_logs_timestamp ON task_logs(timestamp);
```

**Task Results Table**
```sql
CREATE TABLE task_results (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    task_id UUID NOT NULL REFERENCES tasks(id),
    file_name VARCHAR(500) NOT NULL,
    file_path VARCHAR(1000) NOT NULL,
    file_size BIGINT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX idx_task_results_task_id ON task_results(task_id);
```

**API Keys Table**
```sql
CREATE TABLE api_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    key_hash VARCHAR(255) NOT NULL,
    name VARCHAR(100) NOT NULL,
    last_used TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    expires_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX idx_api_keys_user_id ON api_keys(user_id);
CREATE INDEX idx_api_keys_key_hash ON api_keys(key_hash);
```

## 7. Kubernetes Integration

### 7.1 Task Runner Architecture
Tasks are executed as Kubernetes Jobs with the following specifications:
- Each task creates a dedicated Job resource
- Jobs run in isolated namespaces per user
- Resource limits are enforced via Kubernetes resource requests/limits
- GPU tasks use node selector for GPU nodes
- Results are stored in MinIO via S3 API

### 7.2 Development Environment
Local development uses k3d (k3s in Docker) for:
- Lightweight Kubernetes cluster
- Local container registry integration
- Persistent volume claims for data
- Ingress controller for routing

### 7.3 Deployment Strategy
- Backend service as Kubernetes Deployment with multiple replicas
- PostgreSQL as StatefulSet with persistent volumes
- MinIO as StatefulSet with distributed mode
- All services exposed via Kubernetes Services
- Ingress for external access