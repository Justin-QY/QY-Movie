// Local TVBox-compatible mock server used for development / UI smoke tests.
// Usage: node tools/mock-server.mjs [port]
// Then import http://127.0.0.1:8765/config.json in QY Movie.

import http from "node:http";
import zlib from "node:zlib";

const PORT = Number(process.argv[2] || 8765);
const BASE = `http://127.0.0.1:${PORT}`;

const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (const b of buf) c = CRC_TABLE[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
}

function poster(seed, w = 300, h = 450) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 2;
  const raw = Buffer.alloc((w * 3 + 1) * h);
  const hue = (seed * 47) % 360;
  for (let y = 0; y < h; y++) {
    raw[y * (w * 3 + 1)] = 0;
    for (let x = 0; x < w; x++) {
      const i = y * (w * 3 + 1) + 1 + x * 3;
      const v = Math.floor(30 + 70 * (y / h));
      const r = Math.floor(((Math.sin(((x + hue) / w) * Math.PI) + 1) / 2) * 80 + v);
      const g = Math.floor(v * 0.9 + (hue % 60));
      const b = Math.floor(v * 1.1 + 40);
      raw[i] = Math.min(255, r);
      raw[i + 1] = Math.min(255, g);
      raw[i + 2] = Math.min(255, b);
    }
  }
  const idat = zlib.deflateSync(raw);
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", ihdr),
    chunk("IDAT", idat),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function vod(id, name, note, extra = {}) {
  return {
    vod_id: id,
    vod_name: name,
    vod_pic: `${BASE}/poster/${id}.png`,
    vod_remarks: note,
    vod_year: String(2020 + (Number(id) % 6)),
    vod_area: ["大陆", "美国", "日本"][Number(id) % 3],
    type_name: ["电影", "电视剧", "综艺"][Number(id) % 3],
    vod_actor: "测试演员 A, 测试演员 B",
    vod_director: "测试导演",
    vod_content:
      "这是一条本地模拟数据，用于验证 QY Movie 的首页、分类、搜索、详情与播放链路。" +
      "本软件不内置任何影视内容。",
    ...extra,
  };
}

function list(n, prefix = "测试影片") {
  return Array.from({ length: n }, (_, i) => {
    const id = i + 1;
    return vod(
      id,
      `${prefix} ${String(id).padStart(2, "0")}`,
      `更新至第 ${id + 3} 集`,
    );
  });
}

const detail = (id) => {
  const v = vod(id, `测试影片 ${String(id).padStart(2, "0")}`, `全 ${12} 集`);
  v.vod_play_from = "m3u8$$$直链$$$解析";
  v.vod_play_url =
    Array.from({ length: 12 }, (_, i) => `第${i + 1}集$${BASE}/video/${id}-${i + 1}.mp4`).join("#") +
    "$$$" +
    Array.from({ length: 12 }, (_, i) => `第${i + 1}集$${BASE}/video/${id}-${i + 1}.mp4`).join("#") +
    "$$$" +
    Array.from({ length: 12 }, (_, i) => `第${i + 1}集$${BASE}/watch?ep=${i + 1}`).join("#");
  return v;
};

function send(res, code, body, type = "application/json; charset=utf-8") {
  const data = typeof body === "string" ? body : JSON.stringify(body);
  res.writeHead(code, {
    "content-type": type,
    "content-length": Buffer.byteLength(data),
    "cache-control": "no-store",
  });
  res.end(data);
}

const server = http.createServer((req, res) => {
  const url = new URL(req.url, BASE);
  const path = url.pathname;
  console.log(req.method, req.url);

  if (path === "/config.json") {
    return send(res, 200, {
      logo: `${BASE}/poster/9.png`,
      sites: [
        {
          key: "demo",
          name: "本地测试源",
          type: 1,
          api: `${BASE}/api`,
          searchable: 1,
          quickSearch: 1,
          filterable: 1,
        },
        {
          key: "demo_xml",
          name: "XML 测试源",
          type: 0,
          api: `${BASE}/xml`,
          searchable: 1,
        },
      ],
      parses: [
        { name: "测试解析", type: 1, url: `${BASE}/parse?url=`, ext: { flag: ["解析"] } },
      ],
      lives: [{ name: "本地直播测试", url: `${BASE}/live.m3u`, epg: `${BASE}/epg.xml` }],
    });
  }

  if (path === "/poster/") return send(res, 404, { code: 0 });
  if (path.startsWith("/poster/")) {
    const id = Number(path.split("/")[2].replace(".png", "")) || 1;
    const png = poster(id, 300, 450);
    res.writeHead(200, { "content-type": "image/png", "content-length": png.length });
    return res.end(png);
  }

  if (path === "/live.m3u") {
    return send(
      res,
      200,
      `#EXTM3U x-tvg-url="${BASE}/epg.xml"\n` +
        `#EXTINF:-1 tvg-logo="${BASE}/poster/1.png" group-title="央视频道",CCTV-1 综合\n${BASE}/live/cctv1.m3u8\n` +
        `#EXTINF:-1 tvg-logo="${BASE}/poster/2.png" group-title="央视频道",CCTV-2 财经\n${BASE}/live/cctv2.m3u8\n` +
        `#EXTINF:-1 group-title="卫视频道",湖南卫视\n${BASE}/live/hunan.m3u8\n` +
        `#EXTINF:-1 group-title="卫视频道",浙江卫视\n${BASE}/live/zhejiang.m3u8\n`,
      "audio/x-mpegurl; charset=utf-8",
    );
  }

  if (path === "/epg.xml") {
    return send(res, 200, `<?xml version="1.0"?><tv></tv>`, "application/xml");
  }

  if (path === "/hls/test.m3u8") {
    return send(
      res,
      200,
      `#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-KEY:METHOD=AES-128,URI="key.bin"\n` +
        `#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="a",NAME="cn",URI="audio/cn.m3u8"\n` +
        `#EXTINF:4.0,\nseg0.ts\n#EXTINF:4.0,\nseg1.ts\n#EXT-X-ENDLIST\n`,
      "application/vnd.apple.mpegurl",
    );
  }

  if (path === "/hls/key.bin") {
    return send(res, 200, "0123456789abcdef", "application/octet-stream");
  }

  if (path.startsWith("/hls/audio/")) {
    return send(res, 200, "#EXTM3U\n#EXTINF:4,\na0.aac\n", "application/vnd.apple.mpegurl");
  }

  if (path.startsWith("/hls/seg") || path.endsWith(".aac")) {
    return send(res, 200, "segment", "video/mp2t");
  }

  if (path === "/xml") {
    return send(
      res,
      200,
      `<?xml version="1.0" encoding="utf-8"?><rss version="5.1"><class>` +
        `<ty id="1">电影</ty><ty id="2">电视剧</ty></class><list page="1" pagecount="2" pagesize="12" recordcount="24">` +
        list(12)
          .map(
            (v) =>
              `<video><id>${v.vod_id}</id><name>${v.vod_name}</name><pic>${v.vod_pic}</pic>` +
              `<note>${v.vod_remarks}</note><year>${v.vod_year}</year><area>${v.vod_area}</area>` +
              `<type>${v.type_name}</type><des>${v.vod_content}</des></video>`,
          )
          .join("") +
        `</list></rss>`,
      "application/xml; charset=utf-8",
    );
  }

  if (path === "/api") {
    const ac = url.searchParams.get("ac");
    const wd = url.searchParams.get("wd");
    if (wd) {
      return send(res, 200, {
        code: 1,
        page: 1,
        pagecount: 1,
        limit: "20",
        total: 4,
        list: list(4, `搜索：${wd}`),
      });
    }
    if (ac === "detail" || ac === "videolist") {
      const ids = url.searchParams.get("ids");
      if (ids) {
        return send(res, 200, {
          code: 1,
          page: 1,
          pagecount: 1,
          limit: "20",
          total: 1,
          list: [detail(ids)],
        });
      }
      const t = url.searchParams.get("t") || "1";
      const pg = Number(url.searchParams.get("pg") || "1");
      return send(res, 200, {
        code: 1,
        page: pg,
        pagecount: 2,
        limit: "12",
        total: 24,
        list: list(12, `分类 ${t} 第 ${pg} 页`),
      });
    }
    return send(res, 200, {
      class: [
        { type_id: "1", type_name: "电影" },
        { type_id: "2", type_name: "电视剧" },
        { type_id: "3", type_name: "综艺" },
      ],
      filters: {
        "1": [
          {
            key: "area",
            name: "地区",
            value: [
              { n: "全部", v: "" },
              { n: "大陆", v: "大陆" },
              { n: "美国", v: "美国" },
            ],
          },
        ],
      },
      list: list(12, "首页推荐"),
    });
  }

  if (path === "/parse") {
    const target = url.searchParams.get("url") || `${BASE}/video/1-1.mp4`;
    return send(res, 200, {
      code: 200,
      url: target,
      header: { Referer: BASE + "/" },
    });
  }

  if (path.startsWith("/video/")) {
    // Not a real video; enough to exercise URL resolution.
    return send(res, 200, "fake mp4", "video/mp4");
  }

  if (path === "/watch") {
    return send(res, 200, "<html><body>mock web parser page</body></html>", "text/html; charset=utf-8");
  }

  send(res, 404, { code: 0, msg: "not found" });
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`mock TVBox server: ${BASE}/config.json`);
});
