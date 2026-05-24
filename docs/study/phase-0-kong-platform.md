# Phase 0：Kong 平台心智模型（Platform Mental Model）

## 核心定位

Kong 是 **L7 第七层（Layer 7）反向代理（Reverse Proxy）+ 插件平台（Plugin Platform）**，
从经典 **API 网关（API Gateway）** 扩展到 **AI 网关（AI Gateway）**、**Agent 网关（Agent Gateway）**。

## 控制面 vs 数据面（Control Plane / Data Plane）

| 组件 | 英文 | 职责 |
|------|------|------|
| 控制面 | Control Plane (CP) | 配置、策略、分析 — Konnect 或本地 Admin API |
| 数据面 | Data Plane (DP) | Kong Gateway 节点，实际代理流量 |
| 混合模式 | Hybrid Mode | CP 在云端，DP 在企业内网（数据 residency） |

## 核心实体（Core Entities）

| 实体 | 英文 | 作用 |
|------|------|------|
| 服务 | Service | 上游目标（host, port, path） |
| 路由 | Route | 匹配入站请求（path, methods） |
| 消费者 | Consumer | API 客户端身份（API key 所有者） |
| 插件 | Plugin | 中间件：auth → rate limit → sanitize → proxy |
| 上游池 | Upstream | 负载均衡的后端池 |

## 插件链（Plugin Pipeline）示例

```
Client → Authentication → Rate Limit → PII Sanitizer → AI Proxy → Logging → Client
```

**关键区别：** 普通反向代理只看 HTTP 头；AI Proxy 理解 **请求体（Request Body）**，
才能做 PII 脱敏、语义缓存、Token 计量。

## 本地实验

```bash
# Kong AI Gateway 官方 quickstart（需 Docker）
./scripts/kong-ai-quickstart.sh

# 或手动：
curl -Ls https://get.konghq.com/ai | bash
```

详见 [Kong AI Gateway 文档](https://developer.konghq.com/ai-gateway/get-started/)。

## 90 秒口述模板

> Kong 是 L7 反向代理，通过插件链处理 API 和 AI 流量。AI Gateway 理解 LLM 请求体，
> 支持 PII 脱敏、Token 计量、语义路由。Konnect 是控制面，Kong Gateway 是数据面。
> 同一套网关可治理 MCP 和 A2A 流量。
