# iop · Roadmap

> Phase 3（M8-M10，3 个月）。前提：`obs-*` 0.3 + `obs-proc` + `obs-io-ebpf` 完工。

## 双周 13（W31-W32）— eBPF + obs-proc 就绪

| ID | 任务 | 工时 |
|---|---|---|
| IO1.1 | obs-io-ebpf 程序写完（block_rq_issue + complete，ring buffer 输出） | 14h |
| IO1.2 | obs-proc：ProcessInfo + cgroup v2 解析 | 10h |
| IO1.3 | iop 仓库 cargo new + Cargo.toml + 最小 main 加载 eBPF program | 4h |
| IO1.4 | 用户态拉 ring buffer，转 obs_core::IoEvent，stdout 打印验证 | 4h |

## 双周 14（W33-W34）— TUI

| ID | 任务 | 工时 |
|---|---|---|
| IO2.1 | obs-tui::ProcessListWidget + Sparkline | 14h |
| IO2.2 | iop TUI 状态机：collect → aggregate → render | 8h |
| IO2.3 | 排序 / 过滤 keybinding | 4h |
| IO2.4 | snapshot test（TestBackend） | 4h |

## 双周 15（W35-W36）— Pod / Container 归属

| ID | 任务 | 工时 |
|---|---|---|
| IO3.1 | cgroup path → K8s pod_uid / container_id 提取 | 6h |
| IO3.2 | `--group-by pod / container` 聚合 | 4h |
| IO3.3 | （可选）K8s API 反查 namespace/pod-name | 8h |
| IO3.4 | macOS 退路：dtrace 适配（如果时间够） | — |

## 双周 16（W37-W38）— Release Prep

| ID | 任务 | 工时 |
|---|---|---|
| IO4.1 | benchmark vs iotop（startup time / overhead / accuracy） | 6h |
| IO4.2 | docs/k8s-quickstart.md：在 K8s daemonset 部署 | 4h |
| IO4.3 | README 完工 | 4h |
| IO4.4 | cargo-dist + GitHub release | 2h |
| IO4.5 | install.sh + helm chart 占位 | 2h |

## 双周 17（W39-W40）— 发布 + 推广

| ID | 任务 |
|---|---|
| IO5.1 | rc1 → alpha tester → rc2 → 0.1.0 GA |
| IO5.2 | Show HN：`Show HN: iop – an eBPF iotop in Rust, no Python required` |
| IO5.3 | Reddit r/rust + r/linux + r/devops + r/kubernetes |
| IO5.4 | 联动 demo 博客：用 td / ngr / iop 一起诊断一个生产故障 |

## 退路

如果 `iop` 跑不动（eBPF 学习曲线 / 时间预算告急）：
- 退到 taskstats 路径（参考 iotop-c），保留 K8s 归属故事。
- 仍然是 Rust + JSON + 单二进制的差异化。

## DoD

- [ ] 在 K8s 节点上跑能看到 Pod 归属
- [ ] benchmark：启动时间 < 50ms（vs iotop ~200ms）
- [ ] daemonset YAML / helm chart 可用
- [ ] CHANGELOG 完整
