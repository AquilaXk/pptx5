#!/usr/bin/env python3
"""Deterministic Public API Snapshot Generator & CI Guard for pptx5.

Runs rustdoc JSON over all publishable workspace library crates (facade `pptx5`
first, then publishable subcrates sorted alphabetically) and emits a normalized,
rustc-version-tolerant snapshot at `docs/api/public-api.snapshot.txt`.

Usage:
  python3 scripts/public_api_snapshot.py --update
  python3 scripts/public_api_snapshot.py --check
"""

from __future__ import annotations

import argparse
import difflib
import json
import os
import pathlib
import re
import subprocess
import sys
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEFAULT_SNAPSHOT = ROOT / "docs" / "api" / "public-api.snapshot.txt"
FACADE_CRATE = "pptx5"

DOC_HIDDEN_RE = re.compile(r"\bdoc\s*\([^)]*\bhidden\b")


def load_publishable_lib_crates() -> tuple[list[tuple[str, str]], pathlib.Path]:
    """Return ([(pkg_name, lib_ident), ...], target_dir) for publishable lib crates."""
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    meta = json.loads(proc.stdout)
    member_ids = set(meta["workspace_members"])
    target_dir = pathlib.Path(meta["target_directory"])

    crates: list[tuple[str, str]] = []
    for pkg in meta["packages"]:
        if pkg["id"] not in member_ids:
            continue
        publish = pkg.get("publish")
        if publish is not None and len(publish) == 0:
            continue
        lib_target = next(
            (
                t
                for t in pkg.get("targets", [])
                if any(k in ("lib", "rlib") for k in t.get("kind", []))
            ),
            None,
        )
        if lib_target is None:
            continue
        crates.append((pkg["name"], lib_target["name"].replace("-", "_")))

    crates.sort(key=lambda pair: (0 if pair[0] == FACADE_CRATE else 1, pair[0]))
    if not crates:
        raise RuntimeError("No publishable library crates found in workspace metadata")
    return crates, target_dir


def run_rustdoc_json(pkg_name: str, lib_ident: str, target_dir: pathlib.Path) -> dict[str, Any]:
    """Generate and load rustdoc JSON for a single publishable library crate."""
    env = os.environ.copy()
    env["RUSTC_BOOTSTRAP"] = "1"
    proc = subprocess.run(
        [
            "cargo",
            "rustdoc",
            "--lib",
            "-p",
            pkg_name,
            # Features are additive; snapshot the complete public surface.
            "--all-features",
            "--",
            "-Z",
            "unstable-options",
            "--output-format",
            "json",
        ],
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        sys.stderr.write(f"cargo rustdoc JSON failed for crate '{pkg_name}':\n")
        if proc.stdout:
            sys.stderr.write(proc.stdout)
        if proc.stderr:
            sys.stderr.write(proc.stderr)
        raise SystemExit(proc.returncode)

    json_path = target_dir / "doc" / f"{lib_ident}.json"
    if not json_path.is_file():
        raise FileNotFoundError(f"Expected rustdoc JSON output not found: {json_path}")
    return json.loads(json_path.read_text(encoding="utf-8"))


def is_doc_hidden(attrs: Any) -> bool:
    """Detect #[doc(hidden)] across both string and structured rustdoc JSON attrs."""
    if not attrs:
        return False
    for attr in attrs:
        if isinstance(attr, str):
            if attr == "doc_hidden" or DOC_HIDDEN_RE.search(attr):
                return True
        elif isinstance(attr, dict):
            if "doc_hidden" in attr:
                return True
            other = attr.get("other")
            if isinstance(other, str) and DOC_HIDDEN_RE.search(other):
                return True
            doc = attr.get("doc")
            if isinstance(doc, str) and "hidden" in doc:
                return True
            if isinstance(doc, dict) and doc.get("hidden"):
                return True
            if isinstance(doc, list) and any(
                x == "hidden" or (isinstance(x, dict) and x.get("hidden")) for x in doc
            ):
                return True
    return False


def is_non_exhaustive(attrs: Any) -> bool:
    """Detect #[non_exhaustive] across both string and structured rustdoc JSON attrs."""
    if not attrs:
        return False
    for attr in attrs:
        if isinstance(attr, str):
            if "non_exhaustive" in attr:
                return True
        elif isinstance(attr, dict):
            if "non_exhaustive" in attr:
                return True
            other = attr.get("other")
            if isinstance(other, str) and "non_exhaustive" in other:
                return True
    return False


def is_public(item: dict[str, Any]) -> bool:
    return item.get("visibility") == "public"


def inner_entry(item: dict[str, Any]) -> tuple[str, Any]:
    inner = item.get("inner")
    if isinstance(inner, dict) and len(inner) == 1:
        kind, val = next(iter(inner.items()))
        return kind, val
    return "", None


def fmt_path(path_obj: Any) -> str:
    if not isinstance(path_obj, dict):
        return str(path_obj)
    name = path_obj.get("path") or path_obj.get("name") or "?"
    args = fmt_generic_args(path_obj.get("args"))
    return f"{name}{args}"


def fmt_generic_args(args: Any) -> str:
    if not args or not isinstance(args, dict):
        return ""
    if "angle_bracketed" in args:
        ab = args["angle_bracketed"]
        parts: list[str] = []
        for arg in ab.get("args", []):
            if isinstance(arg, str):
                parts.append("_" if arg == "infer" else arg)
            elif isinstance(arg, dict):
                if "lifetime" in arg:
                    parts.append(str(arg["lifetime"]))
                elif "type" in arg:
                    parts.append(fmt_type(arg["type"]))
                elif "const" in arg:
                    c = arg["const"]
                    if isinstance(c, dict):
                        parts.append(str(c.get("value") or c.get("expr") or "_"))
                    else:
                        parts.append(str(c))
                elif "infer" in arg:
                    parts.append("_")
        constraints = ab.get("constraints", ab.get("bindings", []))
        for con in constraints:
            cname = con.get("name", "?")
            cargs = fmt_generic_args(con.get("args"))
            binding = con.get("binding", {})
            if isinstance(binding, dict):
                if "equality" in binding:
                    eq = binding["equality"]
                    if isinstance(eq, dict) and "type" in eq:
                        parts.append(f"{cname}{cargs} = {fmt_type(eq['type'])}")
                    elif isinstance(eq, dict) and "constant" in eq:
                        c = eq["constant"]
                        cval = c.get("value") or c.get("expr") or "_" if isinstance(c, dict) else str(c)
                        parts.append(f"{cname}{cargs} = {cval}")
                    else:
                        parts.append(f"{cname}{cargs} = {fmt_type(eq)}")
                elif "constraint" in binding:
                    bstr = " + ".join(fmt_generic_bound(b) for b in binding["constraint"])
                    parts.append(f"{cname}{cargs}: {bstr}")
        return f"<{', '.join(parts)}>" if parts else ""
    if "parenthesized" in args:
        par = args["parenthesized"]
        ins = ", ".join(fmt_type(t) for t in par.get("inputs", []))
        out = par.get("output")
        ret = f" -> {fmt_type(out)}" if out is not None else ""
        return f"({ins}){ret}"
    return ""


def fmt_generic_bound(bound: Any) -> str:
    if isinstance(bound, str):
        return bound
    if not isinstance(bound, dict):
        return str(bound)
    if "trait_bound" in bound:
        tb = bound["trait_bound"]
        mod = tb.get("modifier", "none")
        prefix = "?" if mod == "maybe" else ("~const " if mod == "maybe_const" else "")
        hrtb = fmt_hrtb(tb.get("generic_params", []))
        return f"{hrtb}{prefix}{fmt_path(tb['trait'])}"
    if "outlives" in bound:
        return str(bound["outlives"])
    if "use" in bound:
        return f"use<{', '.join(str(x) for x in bound['use'])}>"
    return "?"


def fmt_hrtb(params: list[Any]) -> str:
    if not params:
        return ""
    names = [fmt_generic_param(p) for p in params if fmt_generic_param(p)]
    return f"for<{', '.join(names)}> " if names else ""


def fmt_generic_param(param: dict[str, Any]) -> str:
    name = param.get("name", "")
    kind = param.get("kind", {})
    if isinstance(kind, dict):
        if "lifetime" in kind:
            outlives = kind["lifetime"].get("outlives", [])
            if outlives:
                return f"{name}: {' + '.join(outlives)}"
            return name
        if "type" in kind:
            tk = kind["type"]
            if tk.get("is_synthetic"):
                return ""
            out = name
            bounds = tk.get("bounds", [])
            if bounds:
                out += ": " + " + ".join(fmt_generic_bound(b) for b in bounds)
            default = tk.get("default")
            if default is not None:
                out += f" = {fmt_type(default)}"
            return out
        if "const" in kind:
            ck = kind["const"]
            out = f"const {name}: {fmt_type(ck['type'])}"
            default = ck.get("default")
            if default is not None:
                out += f" = {default}"
            return out
    return name


def fmt_generics(generics: Any) -> tuple[str, str]:
    if not isinstance(generics, dict):
        return "", ""
    params = [
        rendered
        for p in generics.get("params", [])
        if (rendered := fmt_generic_param(p))
    ]
    params_str = f"<{', '.join(params)}>" if params else ""

    preds: list[str] = []
    for wp in generics.get("where_predicates", []):
        if "bound_predicate" in wp:
            bp = wp["bound_predicate"]
            hrtb = fmt_hrtb(bp.get("generic_params", []))
            bstr = " + ".join(fmt_generic_bound(b) for b in bp.get("bounds", []))
            preds.append(f"{hrtb}{fmt_type(bp['type'])}: {bstr}")
        elif "region_predicate" in wp:
            rp = wp["region_predicate"]
            bstr = " + ".join(str(b) for b in rp.get("bounds", []))
            preds.append(f"{rp['lifetime']}: {bstr}")
        elif "eq_predicate" in wp:
            ep = wp["eq_predicate"]
            rhs = ep.get("rhs", {})
            rhs_str = fmt_type(rhs["type"]) if isinstance(rhs, dict) and "type" in rhs else fmt_type(rhs)
            preds.append(f"{fmt_type(ep['lhs'])} = {rhs_str}")
    where_str = f" where {', '.join(preds)}" if preds else ""
    return params_str, where_str


def fmt_abi(abi: Any) -> str:
    if abi is None or abi == "Rust":
        return ""
    if isinstance(abi, str):
        return f'extern "{abi}" '
    if isinstance(abi, dict):
        if "Rust" in abi:
            return ""
        key = next(iter(abi.keys()), "")
        if key == "Other":
            return f'extern "{abi[key]}" '
        return f'extern "{key}" '
    return ""


def fmt_type(ty: Any) -> str:
    if ty is None:
        return "()"
    if isinstance(ty, str):
        return "_" if ty == "infer" else ty
    if not isinstance(ty, dict):
        return str(ty)

    if "resolved_path" in ty:
        return fmt_path(ty["resolved_path"])
    if "primitive" in ty:
        return str(ty["primitive"])
    if "generic" in ty:
        return str(ty["generic"])
    if "tuple" in ty:
        elems = ty["tuple"]
        if not elems:
            return "()"
        if len(elems) == 1:
            return f"({fmt_type(elems[0])},)"
        return f"({', '.join(fmt_type(e) for e in elems)})"
    if "slice" in ty:
        return f"[{fmt_type(ty['slice'])}]"
    if "array" in ty:
        arr = ty["array"]
        return f"[{fmt_type(arr['type'])}; {arr['len']}]"
    if "borrowed_ref" in ty:
        ref = ty["borrowed_ref"]
        lt = f"{ref['lifetime']} " if ref.get("lifetime") else ""
        mut = "mut " if ref.get("is_mutable", ref.get("mutable", False)) else ""
        return f"&{lt}{mut}{fmt_type(ref['type'])}"
    if "raw_pointer" in ty:
        ptr = ty["raw_pointer"]
        mut = "mut" if ptr.get("is_mutable", ptr.get("mutable", False)) else "const"
        return f"*{mut} {fmt_type(ptr['type'])}"
    if "impl_trait" in ty:
        bounds = ty["impl_trait"]
        return "impl " + " + ".join(fmt_generic_bound(b) for b in bounds)
    if "dyn_trait" in ty:
        dt = ty["dyn_trait"]
        parts: list[str] = []
        for tr in dt.get("traits", []):
            hrtb = fmt_hrtb(tr.get("generic_params", []))
            parts.append(f"{hrtb}{fmt_path(tr['trait'])}")
        if dt.get("lifetime"):
            parts.append(str(dt["lifetime"]))
        return "dyn " + " + ".join(parts)
    if "qualified_path" in ty:
        qp = ty["qualified_path"]
        st = fmt_type(qp["self_type"])
        args = fmt_generic_args(qp.get("args"))
        tr = qp.get("trait")
        if tr:
            return f"<{st} as {fmt_path(tr)}>::{qp['name']}{args}"
        return f"{st}::{qp['name']}{args}"
    if "function_pointer" in ty or "fn_pointer" in ty:
        fp = ty.get("function_pointer") or ty.get("fn_pointer")
        hrtb = fmt_hrtb(fp.get("generic_params", []))
        header = fp.get("header", {})
        unsafe_kw = "unsafe " if header.get("is_unsafe") else ""
        abi_kw = fmt_abi(header.get("abi"))
        sig = fp.get("sig") or fp.get("decl") or {}
        ins = [fmt_type(p[1]) for p in sig.get("inputs", [])]
        if sig.get("is_c_variadic", sig.get("c_variadic", False)):
            ins.append("...")
        out = sig.get("output")
        ret = f" -> {fmt_type(out)}" if out is not None else ""
        return f"{hrtb}{unsafe_kw}{abi_kw}fn({', '.join(ins)}){ret}"
    if "pat" in ty:
        return fmt_type(ty["pat"].get("type"))
    if "infer" in ty:
        return "_"
    return "?"


def fmt_fn_param(name: str, ptype: Any) -> str:
    if name == "self":
        if isinstance(ptype, dict):
            if ptype.get("generic") == "Self":
                return "self"
            if "borrowed_ref" in ptype:
                ref = ptype["borrowed_ref"]
                if isinstance(ref.get("type"), dict) and ref["type"].get("generic") == "Self":
                    lt = f"{ref['lifetime']} " if ref.get("lifetime") else ""
                    mut = "mut " if ref.get("is_mutable", ref.get("mutable", False)) else ""
                    return f"&{lt}{mut}self"
        return f"self: {fmt_type(ptype)}"
    if name:
        return f"{name}: {fmt_type(ptype)}"
    return fmt_type(ptype)


def fmt_fn_signature(full_name: str, fn_inner: dict[str, Any], prefix: str) -> str:
    header = fn_inner.get("header", {})
    mods = ""
    if header.get("is_const"):
        mods += "const "
    if header.get("is_async"):
        mods += "async "
    if header.get("is_unsafe"):
        mods += "unsafe "
    mods += fmt_abi(header.get("abi"))

    g_params, where_clause = fmt_generics(fn_inner.get("generics"))
    sig = fn_inner.get("sig") or fn_inner.get("decl") or {}
    params = [fmt_fn_param(pname, ptype) for pname, ptype in sig.get("inputs", [])]
    if sig.get("is_c_variadic", sig.get("c_variadic", False)):
        params.append("...")
    out = sig.get("output")
    ret = f" -> {fmt_type(out)}" if out is not None else ""
    return f"{prefix}{mods}fn {full_name}{g_params}({', '.join(params)}){ret}{where_clause}"


def extract_crate_api(doc: dict[str, Any], lib_ident: str) -> list[str]:
    """Extract sorted, deterministic public API lines from one crate's rustdoc JSON."""
    index: dict[str, dict[str, Any]] = {str(k): v for k, v in doc["index"].items()}
    root_id = str(doc["root"])
    root_item = index[root_id]

    # First collect all items defined directly inside reachable public modules so
    # private-module re-exports can be expanded without duplicating public module items.
    direct_public_ids: set[str] = set()
    visited_direct_mods: set[str] = set()

    def collect_direct(mod_id: str) -> None:
        if mod_id in visited_direct_mods:
            return
        visited_direct_mods.add(mod_id)
        mod_item = index.get(mod_id)
        if not mod_item or is_doc_hidden(mod_item.get("attrs")):
            return
        mkind, mval = inner_entry(mod_item)
        if mkind != "module":
            return
        for cid in mval.get("items", []):
            cid_str = str(cid)
            child = index.get(cid_str)
            if not child or not is_public(child) or is_doc_hidden(child.get("attrs")):
                continue
            ckind, _ = inner_entry(child)
            if ckind in ("use", "import"):
                continue
            direct_public_ids.add(cid_str)
            if ckind == "module":
                collect_direct(cid_str)

    collect_direct(root_id)

    lines: set[str] = set()
    visited_mods: set[tuple[str, str]] = set()
    visited_reexport_items: set[tuple[str, str]] = set()

    def emit_inherent_impls(type_path: str, impl_ids: list[Any]) -> None:
        for iid in impl_ids:
            imp = index.get(str(iid))
            if not imp or is_doc_hidden(imp.get("attrs")):
                continue
            ikind, ival = inner_entry(imp)
            if ikind != "impl" or not isinstance(ival, dict):
                continue
            # Exclude trait impls, blanket impls, and compiler-synthesized impls.
            if ival.get("trait") is not None:
                continue
            if ival.get("blanket_impl") is not None:
                continue
            if ival.get("is_synthetic"):
                continue
            for mid in ival.get("items", []):
                mitem = index.get(str(mid))
                if not mitem or not is_public(mitem) or is_doc_hidden(mitem.get("attrs")):
                    continue
                mik, miv = inner_entry(mitem)
                mname = mitem.get("name", "")
                if mik == "function":
                    lines.add(fmt_fn_signature(f"{type_path}::{mname}", miv, prefix="pub "))
                elif mik == "assoc_const":
                    lines.add(f"pub const {type_path}::{mname}: {fmt_type(miv['type'])}")
                elif mik == "assoc_type":
                    rhs = f" = {fmt_type(miv['type'])}" if miv.get("type") is not None else ""
                    lines.add(f"pub type {type_path}::{mname}{rhs}")

    def emit_item(item_id: str, item: dict[str, Any], full_path: str) -> None:
        ikind, ival = inner_entry(item)
        attrs = item.get("attrs")
        ne_prefix = "#[non_exhaustive] " if is_non_exhaustive(attrs) else ""

        if ikind == "module":
            lines.add(f"pub mod {full_path}")
            visit_module(item_id, full_path)
            return

        if ikind == "struct":
            g_params, where_clause = fmt_generics(ival.get("generics"))
            skind = ival.get("kind")
            if skind == "unit":
                lines.add(f"{ne_prefix}pub struct {full_path}{g_params}{where_clause}")
            elif isinstance(skind, dict) and "tuple" in skind:
                slots: list[str] = []
                for fid in skind["tuple"]:
                    if fid is None:
                        slots.append("_")
                    else:
                        fitem = index.get(str(fid))
                        if fitem and is_public(fitem) and not is_doc_hidden(fitem.get("attrs")):
                            _, fty = inner_entry(fitem)
                            slots.append(f"pub {fmt_type(fty)}")
                        else:
                            slots.append("_")
                lines.add(f"{ne_prefix}pub struct {full_path}{g_params}({', '.join(slots)}){where_clause}")
            elif isinstance(skind, dict) and "plain" in skind:
                lines.add(f"{ne_prefix}pub struct {full_path}{g_params}{where_clause}")
                for fid in skind["plain"].get("fields", []):
                    fitem = index.get(str(fid))
                    if fitem and is_public(fitem) and not is_doc_hidden(fitem.get("attrs")):
                        _, fty = inner_entry(fitem)
                        lines.add(f"pub field {full_path}.{fitem['name']}: {fmt_type(fty)}")
            else:
                lines.add(f"{ne_prefix}pub struct {full_path}{g_params}{where_clause}")
            emit_inherent_impls(full_path, ival.get("impls", []))
            return

        if ikind == "enum":
            g_params, where_clause = fmt_generics(ival.get("generics"))
            lines.add(f"{ne_prefix}pub enum {full_path}{g_params}{where_clause}")
            for vid in ival.get("variants", []):
                vitem = index.get(str(vid))
                if not vitem or is_doc_hidden(vitem.get("attrs")):
                    continue
                vne = "#[non_exhaustive] " if is_non_exhaustive(vitem.get("attrs")) else ""
                _, vval = inner_entry(vitem)
                vkind = vval.get("kind")
                vname = vitem.get("name", "")
                if vkind == "plain":
                    lines.add(f"{vne}pub variant {full_path}::{vname}")
                elif isinstance(vkind, dict) and "tuple" in vkind:
                    slots = []
                    for fid in vkind["tuple"]:
                        if fid is None:
                            slots.append("_")
                        else:
                            fitem = index.get(str(fid))
                            if fitem:
                                _, fty = inner_entry(fitem)
                                slots.append(fmt_type(fty))
                            else:
                                slots.append("_")
                    lines.add(f"{vne}pub variant {full_path}::{vname}({', '.join(slots)})")
                elif isinstance(vkind, dict) and "struct" in vkind:
                    fields = []
                    for fid in vkind["struct"].get("fields", []):
                        fitem = index.get(str(fid))
                        if fitem and not is_doc_hidden(fitem.get("attrs")):
                            _, fty = inner_entry(fitem)
                            fields.append(f"{fitem['name']}: {fmt_type(fty)}")
                    lines.add(f"{vne}pub variant {full_path}::{vname} {{ {', '.join(fields)} }}")
            emit_inherent_impls(full_path, ival.get("impls", []))
            return

        if ikind == "trait":
            g_params, where_clause = fmt_generics(ival.get("generics"))
            unsafe_kw = "unsafe " if ival.get("is_unsafe") else ""
            bounds = ival.get("bounds", [])
            bounds_str = ": " + " + ".join(fmt_generic_bound(b) for b in bounds) if bounds else ""
            lines.add(f"pub {unsafe_kw}trait {full_path}{g_params}{bounds_str}{where_clause}")
            for tid in ival.get("items", []):
                titem = index.get(str(tid))
                if not titem or is_doc_hidden(titem.get("attrs")):
                    continue
                tik, tiv = inner_entry(titem)
                tname = titem.get("name", "")
                if tik == "function":
                    lines.add(fmt_fn_signature(f"{full_path}::{tname}", tiv, prefix="pub trait item "))
                elif tik == "assoc_type":
                    tg_params, twhere = fmt_generics(tiv.get("generics"))
                    tbounds = tiv.get("bounds", [])
                    tb_str = ": " + " + ".join(fmt_generic_bound(b) for b in tbounds) if tbounds else ""
                    tdefault = f" = {fmt_type(tiv['type'])}" if tiv.get("type") is not None else ""
                    lines.add(f"pub trait item type {full_path}::{tname}{tg_params}{tb_str}{tdefault}{twhere}")
                elif tik == "assoc_const":
                    lines.add(f"pub trait item const {full_path}::{tname}: {fmt_type(tiv['type'])}")
            return

        if ikind == "function":
            lines.add(fmt_fn_signature(full_path, ival, prefix="pub "))
            return

        if ikind == "type_alias":
            g_params, where_clause = fmt_generics(ival.get("generics"))
            lines.add(f"pub type {full_path}{g_params}{where_clause} = {fmt_type(ival['type'])}")
            return

        if ikind == "constant":
            lines.add(f"pub const {full_path}: {fmt_type(ival['type'])}")
            return

        if ikind == "static":
            mut_kw = "mut " if ival.get("is_mutable", ival.get("mutable", False)) else ""
            lines.add(f"pub static {mut_kw}{full_path}: {fmt_type(ival['type'])}")
            return

    def visit_module(mod_id: str, mod_path: str) -> None:
        key = (mod_id, mod_path)
        if key in visited_mods:
            return
        visited_mods.add(key)

        mod_item = index.get(mod_id)
        if not mod_item or is_doc_hidden(mod_item.get("attrs")):
            return
        mkind, mval = inner_entry(mod_item)
        if mkind != "module":
            return

        for cid in mval.get("items", []):
            cid_str = str(cid)
            child = index.get(cid_str)
            if not child or not is_public(child) or is_doc_hidden(child.get("attrs")):
                continue
            ckind, cval = inner_entry(child)
            if ckind in ("use", "import"):
                source = cval.get("source", "")
                uname = cval.get("name", "")
                is_glob = bool(cval.get("is_glob", False))
                target_id = cval.get("id")
                target = index.get(str(target_id)) if target_id is not None else None

                if is_glob:
                    lines.add(f"pub use {mod_path}::{source}::*")
                    if (
                        target is not None
                        and target.get("crate_id") == 0
                        and not is_doc_hidden(target.get("attrs"))
                        and inner_entry(target)[0] == "module"
                    ):
                        visit_module(str(target_id), mod_path)
                else:
                    lines.add(f"pub use {mod_path}::{uname} => {source}")
                    if (
                        target is not None
                        and target.get("crate_id") == 0
                        and str(target_id) not in direct_public_ids
                        and not is_doc_hidden(target.get("attrs"))
                    ):
                        reexport_key = (str(target_id), f"{mod_path}::{uname}")
                        if reexport_key not in visited_reexport_items:
                            visited_reexport_items.add(reexport_key)
                            emit_item(str(target_id), target, f"{mod_path}::{uname}")
            else:
                cname = child.get("name", "")
                if cname:
                    emit_item(cid_str, child, f"{mod_path}::{cname}")

    if is_doc_hidden(root_item.get("attrs")):
        return []
    visit_module(root_id, lib_ident)
    return sorted(lines)


def build_snapshot() -> tuple[str, int, int]:
    """Generate the full deterministic snapshot text, crate count, and item count."""
    crates, target_dir = load_publishable_lib_crates()
    sections: list[tuple[str, list[str]]] = []
    total_items = 0

    for pkg_name, lib_ident in crates:
        doc = run_rustdoc_json(pkg_name, lib_ident, target_dir)
        items = extract_crate_api(doc, lib_ident)
        sections.append((pkg_name, items))
        total_items += len(items)

    crate_names = ", ".join(pkg_name for pkg_name, _ in sections)
    out_lines = [
        "# pptx5 Public API Snapshot",
        f"# Crates: {len(sections)} ({crate_names})",
        f"# Total public items: {total_items}",
        "# Regenerate: python3 scripts/public_api_snapshot.py --update",
    ]
    for pkg_name, items in sections:
        out_lines.append("")
        out_lines.append(f"## crate {pkg_name} (items: {len(items)})")
        out_lines.extend(items)

    return "\n".join(out_lines) + "\n", len(sections), total_items


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Generate or verify the deterministic pptx5 public API snapshot."
    )
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--update", action="store_true", help="Regenerate the committed snapshot file.")
    mode.add_argument("--check", action="store_true", help="Verify the committed snapshot matches HEAD.")
    parser.add_argument(
        "--snapshot",
        type=pathlib.Path,
        default=DEFAULT_SNAPSHOT,
        help="Path to the snapshot file (default: docs/api/public-api.snapshot.txt).",
    )
    args = parser.parse_args()

    generated, crate_count, total_items = build_snapshot()
    snapshot_path: pathlib.Path = args.snapshot

    if args.update:
        snapshot_path.parent.mkdir(parents=True, exist_ok=True)
        snapshot_path.write_text(generated, encoding="utf-8")
        rel = snapshot_path.relative_to(ROOT) if snapshot_path.is_relative_to(ROOT) else snapshot_path
        print(f"PUBLIC_API_SNAPSHOT=UPDATED path={rel} crates={crate_count} items={total_items}")
        return 0

    if not snapshot_path.is_file():
        sys.stderr.write(
            f"Public API snapshot missing: {snapshot_path}\n"
            "Run: python3 scripts/public_api_snapshot.py --update\n"
        )
        return 1

    committed = snapshot_path.read_text(encoding="utf-8")
    if committed != generated:
        diff = difflib.unified_diff(
            committed.splitlines(keepends=True),
            generated.splitlines(keepends=True),
            fromfile="docs/api/public-api.snapshot.txt (committed)",
            tofile="docs/api/public-api.snapshot.txt (generated)",
        )
        sys.stderr.writelines(diff)
        sys.stderr.write(
            "\nPublic API snapshot mismatch detected.\n"
            "If this public API change is intentional, run:\n"
            "  python3 scripts/public_api_snapshot.py --update\n"
        )
        return 1

    print(f"PUBLIC_API_SNAPSHOT=PASS crates={crate_count} items={total_items}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
