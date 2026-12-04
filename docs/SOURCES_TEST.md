# 公开 TVBox 配置兼容性实测

测试日期：2026-12-05  
测试方式：通过网页版服务端的真实 HTTP 接口读取配置和影视元数据；不下载/不传播视频内容。
仅验证「配置类型 → 站点 → 首页/详情/搜索 → 播放地址 → HLS 代理」技术链路。

> 本项目不提供、不推荐任何具体影视内容；下面只记录公开配置的**格式兼容性**。
> 第三方源可能随时失效、限流或更换域名，请自行判断合法性。

## 1. 用户提供的配置

`https://qist.wyfc.qzz.io/xiaosa/api.json`

| 项目 | 结果 |
| --- | --- |
| 配置下载 | 200 |
| 站点数 | 116 |
| 类型分布 | 全部 `type 3`（Spider） |
| spider | `./spider.jar;md5;...` |
| **实际检查** | 该 `spider.jar` 是 **Android APK，内含 classes.dex**，不是 Java JAR |
| Rust 端可用站点 | **0** |

结论：必须 Android ART/Dalvik 才能运行，JVM 也不行。Rust 原生端无法直接支持。

## 2. 饭太硬 / fantaiying

- `jovian-zhibai/tvbox-sync-config`，`output/fantaiying.json`
- 最后更新：2026-12-04
- 50 个站点，**全部 `type 3`**
- 结论：Spider/JS 源，当前 Rust 端不可用

同仓库同类配置：

| 配置 | 更新 | 站点 | 类型 | 可用 |
| --- | --- | --- | --- | --- |
| `fantaiying.json` | 2026-12-04 | 50 | 全 3 | 0 |
| `eufine/tvbox-json/tvbox.json` | 2026-11-19 | 29 | 全 3 | 0 |
| `contion93/ftyg/db.json` | 2026-11-14 | 50 | 全 3 | 0 |

## 3. 最近更新的可用 CMS 配置

### citong（推荐）

- 仓库：`jovian-zhibai/tvbox-sync-config`
- 文件：`output/citong.json`
- 最后更新：**2026-12-04**
- 站点：126
- 类型：`type 1` 45 个，其余 Spider
- Rust 端支持：**45**

实测：

- 首页：`猫眼资源` 返回 30 条推荐
- 详情：线路 1 条，184 集
- 搜索：17 个站点返回结果
- 播放地址：解析为直链 m3u8
- HLS：主列表 / 子列表 / AES key / TS 分片代理均可用

> 该配置中部分 CMS 站点域名已失效或超时，属于源站问题；其余可用。

### ysc-4k

- 仓库：`Lightconer/tvbox-ysc-config`
- 文件：`output/4k.json`
- 最后更新：2026-12-04
- 站点：53，`type 1` 9 个
- 实测可用 CMS：豪华资源、红牛资源、光速资源

### xiaoma

- 文件：`output/xiaoma.json`
- 最后更新：2026-12-02
- 支持站点：16
- 实测：`天涯采集` 首页 20 条

### laoliubei

- 文件：`output/laoliubei.json`
- 最后更新：2026-11-26
- 支持站点：15
- 实测：`taopian` 首页 30 条

### mdxgh

- 文件：`output/mdxgh.json`
- 支持站点：10
- 抽样站点多超时，可用性一般

## 4. 结论

1. **2026 年新配置绝大多数是 Spider/JS 源**，饭太硬也是；Rust 版无法直接运行。
2. 仍有少量配置保留 `type 1` CMS 接口；`citong` 是本次测试中最新、可用站点最多的一个。
3. 判断一个配置能否被本应用使用：

```bash
# 看 sites[].type 是否包含 0 / 1 / 4
```

4. 已把这些配置加入网页版「源管理」，当前默认使用 `citong`。
5. 如果某个 CMS 站点分类返回空、但首页能出数据，通常是源站只开放了「最新」接口，不是客户端解析错误。

## 5. 免责声明

以上仅用于播放器框架的协议兼容性测试。本项目不内置、不托管、不分发任何影视内容。
第三方配置的合法性、稳定性和内容由提供方与使用者自行负责。
