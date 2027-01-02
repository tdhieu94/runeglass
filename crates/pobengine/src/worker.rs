//! Tiến trình con: nạp PoB và trả lời yêu cầu từng dòng một.

use crate::lua::Lua;
use crate::{Reply, Request, REPLY_PREFIX};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

/// Tham số dòng lệnh để app chạy ở chế độ worker.
pub const FLAG: &str = "--pob-worker";

/// Script Lua của Runeglass (tính chỉ số, dựng build tự tạo).
pub const SCRIPT: &str = include_str!("../lua/runeglass_pob.lua");
/// Vòng đánh của từng skill (bảng `CYCLES`), nạp trước `SCRIPT`.
pub const CYCLES: &str = include_str!("../lua/cycles.lua");
/// Định nghĩa API SimpleGraphic giả (từ PoB, MIT).
const SIMPLE_GRAPHIC: &str = include_str!("../lua/vendor/SimpleGraphic.def.lua");
/// HeadlessWrapper của PoB (MIT), không có trong manifest nên mang theo.
const HEADLESS: &str = include_str!("../lua/vendor/HeadlessWrapper.lua");

/// Đường dẫn thư viện Lua trong thư mục engine.
pub fn lua_library(dir: &Path) -> PathBuf {
    if let Ok(p) = std::env::var("RUNEGLASS_LUA_LIB") {
        return PathBuf::from(p);
    }
    dir.join("runtime").join("lua51.dll")
}

fn reply(out: &mut impl Write, r: Result<String, String>) {
    let r = match r {
        Ok(ok) => Reply {
            ok: Some(ok),
            err: None,
        },
        Err(err) => Reply {
            ok: None,
            err: Some(err),
        },
    };
    let json = serde_json::to_string(&r).unwrap_or_else(|_| "{\"err\":\"json\"}".into());
    let _ = writeln!(out, "{REPLY_PREFIX}{json}");
    let _ = out.flush();
}

/// Mở Lua trong thư mục `src` của PoB và nạp Runeglass + PoB.
pub fn boot(dir: &Path) -> Result<Lua, String> {
    std::env::set_current_dir(dir.join("src"))
        .map_err(|e| format!("không vào được thư mục PoB: {e}"))?;
    let lua = Lua::open(&lua_library(dir)).map_err(|e| e.to_string())?;
    let sep = if cfg!(windows) { "dll" } else { "so" };
    let extra_cpath = std::env::var("RUNEGLASS_LUA_CPATH").unwrap_or_default();
    let prelude = format!(
        "package.path = '../runtime/lua/?.lua;../runtime/lua/?/init.lua;' .. package.path\n\
         package.cpath = '{extra_cpath}../runtime/?.{sep};' .. package.cpath\n\
         arg = {{}}\n\
         print = function(...) local t = {{...}} for i = 1, select('#', ...) do t[i] = tostring(t[i]) end io.stderr:write(table.concat(t, '\\t'), '\\n') end\n"
    );
    lua.exec(&prelude, c"prelude").map_err(|e| e.to_string())?;
    lua.exec(SIMPLE_GRAPHIC, c"_SimpleGraphic.def.lua")
        .map_err(|e| e.to_string())?;
    lua.exec(HEADLESS, c"HeadlessWrapper.lua")
        .map_err(|e| e.to_string())?;
    lua.exec(CYCLES, c"cycles").map_err(|e| e.to_string())?;
    lua.exec(SCRIPT, c"runeglass_pob")
        .map_err(|e| e.to_string())?;
    lua.call(c"runeglass_init", "").map_err(|e| e.to_string())?;
    Ok(lua)
}

/// Vòng lặp worker; trả về mã thoát.
pub fn run(dir: &Path) -> i32 {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    let lua = match boot(dir) {
        Ok(l) => {
            reply(&mut out, Ok("ready".into()));
            l
        }
        Err(e) => {
            reply(&mut out, Err(e));
            return 1;
        }
    };
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let r = match serde_json::from_str::<Request>(&line) {
            Ok(req) => match req.op.as_str() {
                "calc_xml" => lua
                    .call(c"runeglass_calc_xml", &req.arg)
                    .map_err(|e| e.to_string()),
                "item_fit" => lua
                    .call(c"runeglass_item_fit", &req.arg)
                    .map_err(|e| e.to_string()),
                "equip_item" => lua
                    .call(c"runeglass_equip_item", &req.arg)
                    .map_err(|e| e.to_string()),
                "character" => lua
                    .call(c"runeglass_character", &req.arg)
                    .map_err(|e| e.to_string()),
                "report" => lua
                    .call(c"runeglass_report", &req.arg)
                    .map_err(|e| e.to_string()),
                "knowledge" => lua
                    .call(c"runeglass_knowledge", &req.arg)
                    .map_err(|e| e.to_string()),
                "synergy" => lua
                    .call(c"runeglass_synergy", &req.arg)
                    .map_err(|e| e.to_string()),
                "conditions" => lua
                    .call(c"runeglass_conditions", &req.arg)
                    .map_err(|e| e.to_string()),
                "codex" => lua.call(c"runeglass_codex", "").map_err(|e| e.to_string()),
                "items" => lua.call(c"runeglass_items", "").map_err(|e| e.to_string()),
                "impale" => lua
                    .call(c"runeglass_impale", &req.arg)
                    .map_err(|e| e.to_string()),
                "lab_screen" => lua
                    .call(c"runeglass_lab_screen", &req.arg)
                    .map_err(|e| e.to_string()),
                "lab_build" => lua
                    .call(c"runeglass_lab_build", &req.arg)
                    .map_err(|e| e.to_string()),
                "lab_gains" => lua
                    .call(c"runeglass_lab_gains", &req.arg)
                    .map_err(|e| e.to_string()),
                "lab_pick" => lua
                    .call(c"runeglass_lab_pick", &req.arg)
                    .map_err(|e| e.to_string()),
                "lab_swap" => lua
                    .call(c"runeglass_lab_swap", &req.arg)
                    .map_err(|e| e.to_string()),
                "lab_kit" => lua
                    .call(c"runeglass_lab_kit", &req.arg)
                    .map_err(|e| e.to_string()),
                "advise" => lua
                    .call(c"runeglass_advise", &req.arg)
                    .map_err(|e| e.to_string()),
                "calc_gen" => lua
                    .call(c"runeglass_calc_gen", &req.arg)
                    .map_err(|e| e.to_string()),
                other => Err(format!("lệnh lạ: {other}")),
            },
            Err(e) => Err(e.to_string()),
        };
        reply(&mut out, r);
    }
    0
}

#[cfg(test)]
mod tests {
    /// Lệnh của worker, hàm Lua và nơi gọi phải đi cùng nhau: thiếu một nơi là lỗi lúc chạy, thừa là mã chết.
    #[test]
    fn every_op_has_a_lua_function_and_a_caller() {
        let lua = include_str!("../lua/runeglass_pob.lua");
        let worker = include_str!("worker.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        let callers = [include_str!("lib.rs"), include_str!("advise.rs")].concat();
        let in_worker: Vec<&str> = worker
            .split("c\"runeglass_")
            .skip(1)
            .map(|s| &s[..s.find('"').unwrap()])
            .filter(|n| !["init", "pob"].contains(n))
            .collect();
        assert!(in_worker.len() > 10, "{in_worker:?}");
        for op in &in_worker {
            assert!(
                lua.contains(&format!("function runeglass_{op}(")),
                "Lua thiếu {op}"
            );
            assert!(
                callers.contains(&format!("(\"{op}\",")),
                "không nơi nào gọi {op}"
            );
        }
        for f in lua.split("\nfunction runeglass_").skip(1) {
            let name = &f[..f.find('(').unwrap()];
            let uses = lua.matches(&format!("runeglass_{name}(")).count();
            assert!(
                name == "init" || in_worker.contains(&name) || uses > 1,
                "hàm Lua không ai dùng: runeglass_{name}"
            );
        }
    }

    /// Mỗi mã điều kiện trong `cycles.lua` phải có chữ ở cả hai ngôn ngữ, và ngược lại.
    #[test]
    fn every_cycle_condition_is_explained() {
        let mut why = std::collections::BTreeSet::new();
        let mut uses = std::collections::BTreeSet::new();
        for line in super::CYCLES
            .lines()
            .filter(|l| l.contains("Player = {") && !l.trim_start().starts_with("--"))
        {
            if let Some((_, rest)) = line.split_once("needs = {") {
                let inner = &rest[..rest.find('}').unwrap()];
                why.extend(
                    inner
                        .split(',')
                        .map(|x| x.split('"').rev().nth(1).unwrap().to_string()),
                );
            }
        }
        for line in super::CYCLES
            .lines()
            .filter(|l| !l.trim_start().starts_with("--"))
        {
            for rest in line.split("uses = \"").skip(1) {
                uses.insert(rest[..rest.find('"').unwrap()].to_string());
            }
        }
        assert!(why.len() > 5 && uses.len() > 1, "{why:?} {uses:?}");
        let text = include_str!("../../../apps/desktop/src/i18n.ts");
        for (key, codes) in [("cyWhy: {", &why), ("cyUses: {", &uses)] {
            let blocks: Vec<&str> = text.split(key).skip(1).collect();
            assert_eq!(blocks.len(), 2, "{key}");
            for block in blocks {
                let block = &block[..block.find("} as Record").unwrap()];
                for c in codes {
                    assert!(block.contains(&format!("{c}: \"")), "{key} thiếu {c}");
                }
                assert_eq!(block.matches(": \"").count(), codes.len(), "{key} thừa chữ");
            }
        }
    }

    /// Mức kháng boss trong Lua là trung bình của bosses.json: cập nhật file đó thì phải sửa số này theo.
    #[test]
    fn boss_resistance_matches_the_codex() {
        let d: serde_json::Value =
            serde_json::from_str(include_str!("../../buildgen/data/codex/bosses.json")).unwrap();
        let all: Vec<f64> = d["items"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|b| ["fire", "cold", "lightning"].map(|e| b["resist"][e].as_f64().unwrap()))
            .collect();
        let mean = (all.iter().sum::<f64>() / all.len() as f64).round();
        assert!(
            super::SCRIPT.contains(&format!("BOSS_RESIST = {mean},")),
            "trung bình trong bosses.json là {mean}"
        );
    }

    /// Thời gian Purple Flame trong Lua là số ghi ở từ khoá của game.
    #[test]
    fn purple_flame_duration_matches_the_codex() {
        let keywords = include_str!("../../buildgen/data/codex/keywords.json");
        let line = keywords
            .lines()
            .find(|l| l.contains(r#""id":"FlamesOfChayula""#))
            .unwrap();
        let (_, rest) = line.split_once("extra Chaos damage for ").unwrap();
        let seconds = rest.split(' ').next().unwrap();
        assert!(super::SCRIPT.contains(&format!("FLAME_SECONDS = {seconds},")));
    }
}
