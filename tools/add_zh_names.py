"""Add Chinese names (name_zh) to Satisfactory and Factorio game data (Xinyu 2026-11-24: 「可以全中文切换」).

Source: FactorioLab (MIT) i18n at commit a61e43fd, copied to data/raw/i18n/:
  - factoriolab-sfy-zh.json + factoriolab-sfy-data.json (Satisfactory; matched to our Docs.json
    class names by English name, case-insensitive)
  - factoriolab-2.0-zh.json, factoriolab-spa-zh.json, factoriolab-2x1-zh.json (Factorio; same ids as
    ours; Space Age / 2.1 sets look in their own file first, then 2.0)
Names FactorioLab lacks are in MANUAL (MINE translations, marked so in data/SOURCE.md).
Run: python -I tools/add_zh_names.py
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RAW = os.path.join(ROOT, "data", "raw", "i18n")

# English name -> Chinese, for names FactorioLab has no entry for (MINE)
MANUAL = {
    "Electricity (MW)": "电力 (MW)",
    "Biomass Burner": "生物质燃烧炉",
    "Coal-Powered Generator": "燃煤发电机",
    "Fuel-Powered Generator": "燃料发电机",
    "SAM": "SAM 矿石",
    "Leached Iron ingot": "浸滤铁锭",
    "Leached Iron Ingot": "浸滤铁锭",
    "Converter": "转化器",
    "Quantum Encoder": "量子编码器",
}

# HUB milestone names (memo step 21). WIKI: the names satisfactory.wiki.gg's Chinese pages use (The HUB/zh,
# MAM/zh, Conveyor Belts/zh, AWESOME Sink/zh, Customizer/zh, Hard Drive/zh, Oil Extractor/zh; read 2026-12-04,
# traditional characters written as simplified). ITEM: the FactorioLab item name the app already shows.
# Everything else is MINE: the wiki has no Chinese milestone list.
MILESTONE_ZH = {
    "Base Building": "基础建设",  # WIKI
    "Field Research": "野外研究",  # WIKI
    "Logistics": "物流",  # WIKI pattern (N级物流)
    "Jump Pads": "弹跳垫",
    "Logistics Mk.2": "2级物流",  # WIKI
    "Obstacle Clearing": "障碍清理",
    "Part Assembly": "零件组装",
    "Resource Sink Bonus Program": "资源回收奖励项目",  # WIKI
    "Basic Steel Production": "基础钢铁生产",  # WIKI
    "Coal Power": "燃煤发电",
    "Enhanced Asset Security": "强化资产安全",
    "Vehicular Transport": "车辆运输",  # WIKI
    "Advanced Steel Production": "高级钢铁生产",
    "Expanded Power Infrastructure": "电力基础设施扩建",
    "FICSIT Blueprints": "FICSIT 蓝图",
    "Hypertubes": "超级管道",
    "Logistics Mk.3": "3级物流",  # WIKI
    "Fluid Packaging": "流体包装",
    "Jetpack": "喷射背包",  # ITEM
    "Logistics Mk.4": "4级物流",  # WIKI
    "Oil Processing": "石油加工",  # WIKI
    "Petroleum Power": "石油发电",
    "FICSIT Blueprints Mk.2": "FICSIT 蓝图 Mk.2",
    "Industrial Manufacturing": "工业生产",  # WIKI
    "Monorail Train Technology": "单轨列车技术",
    "Pipeline Engineering Mk.2": "2级管道工程",
    "Railway Signalling": "铁路信号",
    "Bauxite Refinement": "铝土矿精炼",
    "Control System Development": "控制系统开发",
    "Hazmat Suit": "防护服",  # ITEM
    "Hoverpack": "悬浮背包",  # ITEM
    "Logistics Mk.5": "5级物流",  # WIKI
    "Advanced Aluminum Production": "高级铝生产",
    "Aeronautical Engineering": "航空工程",
    "Leading-Edge Production": "尖端生产",
    "Nuclear Power": "核能发电",
    "Particle Enrichment": "粒子富集",
    "FICSIT Blueprints Mk.3": "FICSIT 蓝图 Mk.3",
    "Matter Conversion": "物质转化",
    "Peak Efficiency": "极致效率",  # WIKI
    "Quantum Encoding": "量子编码",
    "Spatial Energy Regulation": "空间能量调节",
}

# MAM research nodes not named after an item (MINE; FICSMAS nodes left in English, the planner never uses them)
MAM_ZH = {
    "Hog Research": "野猪研究",
    "Hatcher Research": "孵化巢研究",
    "Stinger Research": "刺蛛研究",
    "Spitter Research": "吐射兽研究",
    "Expanded Toolbelt": "工具栏扩展",
    "Bio-Organic Properties": "生物有机特性",
    "Structural Analysis": "结构分析",
    "Hostile Organism Detection": "敌对生物探测",
    "Protein Inhaler": "蛋白质气雾剂",
    "Inflated Pocket Dimension": "口袋空间扩容",
    "SAM Reanimation": "SAM 活化",
    "SAM Analysis": "SAM 分析",
    "Alien Energy Harnessing": "外星能量利用",
    "Alien Power Matrix": "外星能量矩阵",
    "Manual Depot Uploader": "手动仓库上传器",
    "Dimensional Depot": "维度仓库",
    "Mercer Sphere Analysis": "梅瑟尔球分析",
    "Somersloop Analysis": "索莫晶体分析",
    "Power Augmenter": "能量增幅器",
    "Production Amplifier": "生产增幅器",
    "Caterium": "钦金",
    "Caterium Electronics": "钦金电子",
    "Smart Splitter": "智能分流器",
    "Programmable Splitter": "可编程分流器",
    "Power Switch": "电源开关",
    "Priority Power Switch": "优先电源开关",
    "Power Poles Mk.2": "2级电线杆",
    "Power Poles Mk.3": "3级电线杆",
    "Bullet Guidance System": "子弹制导系统",
    "Geothermal Generator": "地热发电机",
    "Synthetic Polyester Fabric": "合成聚酯纤维",
    "Medical Properties": "医疗特性",
    "Vitamin Inhaler": "维生素气雾剂",
    "Therapeutic Inhaler": "治疗气雾剂",
    "Toxic Cellular Modification": "毒性细胞改造",
    "Nutritional Processor": "营养处理器",
    "Nutritional Inhaler": "营养气雾剂",
    "Overclock Production": "超频生产",
    "Slug Scanning": "蛞蝓扫描",
    "Quartz": "石英",
    "Explosive Resonance Application": "爆炸共振应用",
    "Signal Systems": "信号系统",
    "Radio Signal Scanning": "无线电信号扫描",
    "Radar Technology": "雷达技术",
    "Volatile Applications": "挥发物应用",
    "Nuclear Deterrent Development": "核威慑开发",
    "Experimental Power Generation": "实验性发电",
    "The Explorer": "探索者",
}


def load(name):
    with open(os.path.join(RAW, name), encoding="utf8") as f:
        return json.load(f)


def satisfactory():
    data = load("factoriolab-sfy-data.json")
    zh = load("factoriolab-sfy-zh.json")
    by_name = {}
    for i in data["items"]:
        z = zh["items"].get(i["id"])
        if z:
            by_name[i["name"].lower()] = z
    for r in data["recipes"]:
        z = zh["recipes"].get(r["id"]) or zh["items"].get(r["id"])
        if z:
            by_name.setdefault(r["name"].lower(), z)
    for k, v in MANUAL.items():
        by_name.setdefault(k.lower(), v)

    def name_of(en):
        z = by_name.get(en.lower())
        if z:
            return z
        # generator recipes "Building: Fuel"
        if ": " in en:
            a, b = en.split(": ", 1)
            za, zb = by_name.get(a.lower()), by_name.get(b.lower())
            if za and zb:
                return f"{za}：{zb}"
        return None

    p = os.path.join(ROOT, "data", "game-data.json")
    with open(p, encoding="utf8") as f:
        g = json.load(f)
    missing = []
    for key in ("items", "recipes", "buildings"):
        for x in g[key]:
            z = name_of(x["name"])
            if z:
                x["name_zh"] = z
            else:
                missing.append(x["name"])
    # MAM research nodes: item names where the node is named after one (plural or "The X" too), else MAM_ZH
    for n in g["progression"]["mam_nodes"]:
        en = n["name"]
        z = MAM_ZH.get(en) or name_of(en) or name_of(en.rstrip("s")) or (en.startswith("The ") and name_of(en[4:]))
        if not z and en.startswith("Depot Expansion ("):
            z = "仓库扩容 " + en[len("Depot Expansion "):]
        if not z and en.startswith("Upload Upgrade: "):
            z = "上传升级：" + en[len("Upload Upgrade: "):].replace("/min", "/分")
        if z:
            n["name_zh"] = z
    # build costs (extractors and other buildings the speedrun lists that are not production buildings)
    for b in g["progression"]["building_costs"].values():
        z = name_of(b["name"])
        if z:
            b["name_zh"] = z
    for m in g["progression"]["milestones"]:
        z = MILESTONE_ZH.get(m["name"])
        if z:
            m["name_zh"] = z
        else:
            missing.append(m["name"])
    with open(p, "w", encoding="utf8", newline="\n") as f:
        json.dump(g, f, ensure_ascii=False, separators=(",", ":"))
    print(f"satisfactory: {len(missing)} without a Chinese name: {missing}")


def factorio():
    base = load("factoriolab-2.0-zh.json")
    extra = {"factorio-2x1.json": load("factoriolab-2x1-zh.json"), "factorio-spa.json": load("factoriolab-spa-zh.json"),
             "factorio-2q1.json": load("factoriolab-spa-zh.json")}
    for fn in ("factorio.json", "factorio-2q1.json", "factorio-2x1.json", "factorio-spa.json"):
        e = extra.get(fn, {"items": {}, "recipes": {}})
        zh = {k: {**base.get(k, {}), **e.get(k, {})} for k in ("items", "recipes")}
        p = os.path.join(ROOT, "data", fn)
        if not os.path.exists(p):
            continue
        with open(p, encoding="utf8") as f:
            g = json.load(f)
        n = miss = 0
        for key in ("items", "recipes", "buildings"):
            for x in g.get(key, []):
                z = zh["items"].get(x["id"]) if key != "recipes" else (zh["recipes"].get(x["id"]) or zh["items"].get(x["id"]))
                if not z and key == "recipes" and x["id"].endswith("-recycling"):
                    # "<item>-recycling" (MINE: 「X 回收」, as the game's 回收 recipes read)
                    it = zh["items"].get(x["id"][: -len("-recycling")])
                    z = f"{it}回收" if it else None
                if not z and x["id"] == "heat":
                    z = "热能"
                if z:
                    x["name_zh"] = z
                    n += 1
                else:
                    miss += 1
        # modules / sprays, beacons, planets, research productivity (Space Age)
        locs = {**base.get("locations", {}), **e.get("locations", {})}
        for x in g.get("effects", []):
            z = zh["items"].get(x.get("item") or x["id"])
            if z:
                x["name_zh"] = z
        for x in g.get("beacons", []):
            z = zh["items"].get(x["id"])
            if z:
                x["name_zh"] = z
        for x in g.get("locations", []):
            z = locs.get(x["id"]) or zh["items"].get(x["id"])
            if z:
                x["name_zh"] = z
        for x in g.get("research", []):
            stem = x["id"][: -len("-productivity")] if x["id"].endswith("-productivity") else x["id"]
            # MINE: "asteroid" productivity boosts the asteroid crushing recipes (星块 = asteroid chunk)
            z = zh["items"].get(stem) or zh["recipes"].get(stem) or {"asteroid": "星块"}.get(stem)
            if z:
                x["name_zh"] = f"{z}产能"  # MINE: 「X产能」 as the tech reads in game
        with open(p, "w", encoding="utf8", newline="\n") as f:
            json.dump(g, f, ensure_ascii=False, separators=(",", ":"))
        print(f"{fn}: {n} named, {miss} without")


if __name__ == "__main__":
    satisfactory()
    factorio()
    sys.exit(0)
