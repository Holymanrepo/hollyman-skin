"""
Clean-Room Hollyman 2.0 UI Enhancements Builder (Schema 2)
==========================================================
Reads ONLY vanilla FM27 VTAs from `D:\\FM27 YEDEK` and generates a compact,
zero-SI-copyright multi-object binary delta (`patches/hm-quick-advance.json`)
for `ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle`:

  1. SecondaryNavigationBar (pid=4643068090026484269)
     Left-side Quick Advance bar: `7D` | `30D` | localized `NEXT FIXTURE` (TID 12071)
     using child Label / SIText (zero blank labels, zero `{string#1}` placeholders)
     and FM27 native ReturnNextWeek / ReturnNextMonth / ReturnNextMatch + GoOnHolidayEvent.

  2. TacticalPlannerCollapsablePitchesSingle (pid=-4411574370150944845)
     Adds session-persistent `hm_pitch_idx` (Int|0..5) and 5 chained native SIStyleSetters
     (`hm-pitch-1` .. `hm-pitch-5`) wrapping `collapse-switch` (index 0 = FM Default).

  3. TacticalPlannerTeamShapePitchHeader (pid=-3533848660192749266)
     Adds `hm_pitch_idx` to BindingExpect and inserts a cyclic 6-state BindableSwitchElement
     (`hm-pitch-switch`: FM -> 1/5 -> 2/5 -> 3/5 -> 4/5 -> 5/5 -> FM) in RHS right before
     the collapse («) button.
"""
from __future__ import annotations

import base64
import copy
import hashlib
import json
import struct
from pathlib import Path

import UnityPy
from UnityPy.helpers import TypeTreeHelper as _tth


def _patch_unitypy_null_ref_writer() -> None:
    """Fix UnityPy TypeTreeHelper.write_value missing `if ref_type_nodes is None: continue` for rid == -2."""
    orig_write = _tth.write_value

    def patched_write(value, node, writer, config):
        if node.m_Type == "ReferencedObject":
            align = _tth.metaflag_is_aligned(node.m_MetaFlag)
            for child in node.m_Children:
                if child.m_Type == "ReferencedObjectData":
                    ref_type_nodes = _tth.get_ref_type_node(value, config.assetsfile)
                    if ref_type_nodes is None:
                        continue
                    patched_write(value[child.m_Name], ref_type_nodes, writer, config)
                else:
                    patched_write(value[child.m_Name], child, writer, config)
            if align:
                writer.align_stream()
            return
        return orig_write(value, node, writer, config)

    _tth.write_value = patched_write


_patch_unitypy_null_ref_writer()

VANILLA_BUNDLE = Path(
    r"D:\FM27 YEDEK\YEDEK KLASÖRÜ\StandaloneWindows64\ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle"
)
REPO_ROOT = Path(__file__).resolve().parent.parent
DELTA_OUT = REPO_ROOT / "skin" / "hollyman-27" / "patches" / "hm-quick-advance.json"
BUNDLE_NAME = "ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle"

PID_SECNAV = 4643068090026484269
PID_PITCH_SINGLE = -4411574370150944845
PID_PITCH_HEADER = -3533848660192749266


def _binding_path_block(path: str) -> bytes:
    raw = path.encode("ascii")
    assert len(raw) < 255
    return struct.pack("<I", 3 + len(raw)) + bytes([1, 1, len(raw)]) + raw


def build_set_datastore_event(src_path: str, dst_path: str) -> list[int]:
    """Single SetDatastoreValueEvent (d9 0f e1 57): src_path -> dst_path."""
    ev = (
        bytes([0xD9, 0x0F, 0xE1, 0x57, 0x01])
        + _binding_path_block(src_path)
        + _binding_path_block(dst_path)
        + bytes([0x00, 0x00])
    )
    return list(bytes([1, 1, 1, 1, 1]) + struct.pack("<I", len(ev)) + ev)


def build_quick_holiday_events(const_name: str) -> list[int]:
    """
    Native FM27 2-step event stream:
      1) SetDatastoreValueEvent (d9 0f e1 57): <const_name> -> holiday.ReturnDateType
      2) GoOnHolidayEvent       (01 21 7b 2d): holiday (ReturnFromHoliday = false)
    """
    ev1 = (
        bytes([0xD9, 0x0F, 0xE1, 0x57, 0x01])
        + _binding_path_block(const_name)
        + _binding_path_block("holiday.ReturnDateType")
        + bytes([0x00, 0x00])
    )
    ev2 = (
        bytes([0x01, 0x21, 0x7B, 0x2D, 0x01])
        + _binding_path_block("holiday")
        + bytes([0x00])
    )
    stream = (
        bytes([1, 1, 1, 2])
        + bytes([1]) + struct.pack("<I", len(ev1)) + ev1
        + bytes([1]) + struct.pack("<I", len(ev2)) + ev2
    )
    return list(stream)


def build_translation_arg_bytes(game_id: int, fallback: str) -> list[int]:
    """SI.Translation.TranslationID VisualArg payload for SIText.TextBinding."""
    type_str = b"SI.VisualScripting.GenericVisualArg`1[SI.Translation.TranslationID]"
    fb = fallback.encode("ascii")
    arg_body = bytes([len(type_str)]) + type_str + struct.pack("<I", game_id) + bytes([1, len(fb)]) + fb
    return list(bytes([1]) + struct.pack("<I", len(arg_body)) + arg_body)


def build_bool_cond_setter_args(src_path: str, dst_path: str, cond_bool_path: str) -> list[int]:
    """
    Build VisualArg stream for BindingSetter bool-conditioned copy (GUID 5116d1eea3b6b50438201e93682cd198):
      1) BindingPath(src_path)
      2) BindingPath(dst_path)
      3) Boolean(false)
      4) StructList<BooleanArg>([ (cond_bool_path, invert=false) ])
      5) Enum LogicOperator = 0 (AND)
    """
    def pack_arg(type_name: bytes, payload: bytes) -> bytes:
        body = bytes([len(type_name)]) + type_name + payload
        return struct.pack("<I", len(body)) + body

    src_b = src_path.encode("ascii")
    dst_b = dst_path.encode("ascii")
    cond_b = cond_bool_path.encode("ascii")

    a1 = pack_arg(
        b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]",
        bytes([1, len(src_b)]) + src_b,
    )
    a2 = pack_arg(
        b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]",
        bytes([1, len(dst_b)]) + dst_b,
    )
    a3 = pack_arg(b"SI.VisualScripting.BooleanVisualArg", bytes([0]))
    a4 = pack_arg(
        b"SI.VisualScripting.StructListVisualArg`1[SI.Bindable.BooleanArg]",
        bytes([1, 1, len(cond_b)]) + cond_b + bytes([0]),
    )
    a5 = pack_arg(
        b"SI.VisualScripting.EnumVisualArg`1[SI.VisualScripting.VisibleFunctions+LogicOperator]",
        struct.pack("<I", 0),
    )
    return list(bytes([5]) + a1 + a2 + a3 + a4 + a5)


def build_int_eq_style_args(binding_path: str, eq_val: int, true_class: str, false_class: str = "") -> list[int]:
    """
    Build VisualArg stream for BindIntComparisonToAOrBUssClass (GUID 140747f179a528b4b9e2447e9eb7122f):
      1) BindingPath(binding_path)
      2) Enum ComparisonOperator = 2 (Equals)
      3) Int32(eq_val)
      4) String(true_class)
      5) String(false_class)
      6) Bool(true)
      7) Bool(true)
    """
    def pack_arg(type_name: bytes, payload: bytes) -> bytes:
        body = bytes([len(type_name)]) + type_name + payload
        return struct.pack("<I", len(body)) + body

    bp_bytes = binding_path.encode("ascii")
    tc_bytes = true_class.encode("ascii")
    fc_bytes = false_class.encode("ascii")

    a1 = pack_arg(
        b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]",
        bytes([1, len(bp_bytes)]) + bp_bytes,
    )
    a2 = pack_arg(
        b"SI.VisualScripting.EnumVisualArg`1[SI.VisualScripting.GeneralVisualFunction+ComparisonOperator]",
        struct.pack("<I", 2),  # Equals
    )
    a3 = pack_arg(b"SI.VisualScripting.Int32VisualArg", struct.pack("<i", eq_val))
    a4 = pack_arg(b"SI.VisualScripting.StringVisualArg", bytes([1, len(tc_bytes)]) + tc_bytes)
    a5 = pack_arg(b"SI.VisualScripting.StringVisualArg", bytes([1, len(fc_bytes)]) + fc_bytes)
    a6 = pack_arg(b"SI.VisualScripting.BooleanVisualArg", bytes([1]))
    a7 = pack_arg(b"SI.VisualScripting.BooleanVisualArg", bytes([1]))
    return list(bytes([7]) + a1 + a2 + a3 + a4 + a5 + a6 + a7)


def make_ve_asset(
    rid: int,
    parent_rid: int,
    elem_id: int,
    full_type: str,
    classes: list[str],
    data_rid: int,
    children: list[int],
) -> dict:
    return {
        "rid": rid,
        "type": {
            "class": "VisualElementAsset",
            "ns": "UnityEngine.UIElements",
            "asm": "UnityEngine.UIElementsModule",
        },
        "data": {
            "m_FullTypeName": full_type,
            "m_XmlNamespace": {"prefix": "", "resolvedNamespace": ""},
            "m_Id": elem_id,
            "m_Parent": {"rid": parent_rid},
            "m_Children": [{"rid": c} for c in children],
            "m_VisualTreeAsset": {"m_FileID": 0, "m_PathID": 0},
            "m_NamespaceDefinitions": [],
            "m_Properties": [],
            "m_RuleIndex": -1,
            "m_Classes": classes,
            "m_StylesheetPaths": [],
            "m_Stylesheets": [],
            "m_SerializedData": {"rid": data_rid},
            "m_SkipClone": 0,
        },
    }


def make_delta(orig: bytes, patched: bytes) -> list[dict]:
    """O(N) exact binary delta using 32-byte anchors."""
    ops: list[dict] = []
    i = 0
    j = 0
    n_orig = len(orig)
    n_pat = len(patched)

    def emit_copy(off: int, length: int) -> None:
        if length <= 0:
            return
        if ops and ops[-1]["op"] == "copy" and ops[-1]["offset"] + ops[-1]["len"] == off:
            ops[-1]["len"] += length
        else:
            ops.append({"op": "copy", "offset": off, "len": length})

    def emit_insert(chunk: bytes) -> None:
        if not chunk:
            return
        if ops and ops[-1]["op"] == "insert":
            prev = base64.b64decode(ops[-1]["data"])
            ops[-1]["data"] = base64.b64encode(prev + chunk).decode("ascii")
        else:
            ops.append({"op": "insert", "data": base64.b64encode(chunk).decode("ascii")})

    ANCHOR = 32
    while j < n_pat:
        if i < n_orig and orig[i] == patched[j]:
            start_i = i
            while i < n_orig and j < n_pat and orig[i] == patched[j]:
                i += 1
                j += 1
            emit_copy(start_i, i - start_i)
            continue

        found = False
        for look in range(0, min(512, n_pat - j - ANCHOR + 1)):
            needle = patched[j + look : j + look + ANCHOR]
            pos = orig.find(needle, i)
            if pos != -1 and pos - i < 512:
                emit_insert(patched[j : j + look])
                i = pos
                j += look
                found = True
                break
        if not found:
            emit_insert(patched[j:])
            break
    return ops


def apply_delta(orig: bytes, ops: list[dict]) -> bytes:
    out = bytearray()
    for step in ops:
        if step["op"] == "copy":
            off = step["offset"]
            out.extend(orig[off : off + step["len"]])
        elif step["op"] == "insert":
            out.extend(base64.b64decode(step["data"]))
        else:
            raise ValueError(f"Unknown op: {step['op']}")
    return bytes(out)


def main() -> None:
    if not VANILLA_BUNDLE.is_file():
        raise SystemExit(f"Vanilla FM27 bundle not found: {VANILLA_BUNDLE}")

    env = UnityPy.load(str(VANILLA_BUNDLE))

    # 1. Extract clean vanilla UxmlSerializedData templates
    tpl_remapper = None
    tpl_vars = None
    tpl_setter = None
    tpl_enabled = None
    tpl_button = None
    tpl_label = None
    tpl_sitext = None
    tpl_stylesetter = None
    tpl_switch = None

    objs = {}
    trees = {}
    orig_raws = {}

    for obj in env.objects:
        if obj.type.name != "MonoBehaviour":
            continue
        if obj.path_id in (PID_SECNAV, PID_PITCH_SINGLE, PID_PITCH_HEADER):
            objs[obj.path_id] = obj
            orig_raws[obj.path_id] = bytes(obj.get_raw_data())
            trees[obj.path_id] = obj.read_typetree()
        raw = obj.get_raw_data()
        if (
            tpl_remapper is None
            or tpl_vars is None
            or tpl_setter is None
            or tpl_enabled is None
            or tpl_button is None
            or tpl_label is None
            or tpl_sitext is None
            or tpl_stylesetter is None
            or tpl_switch is None
        ):
            if any(
                k in raw
                for k in (
                    b"GoOnHolidayCard",
                    b"GoOnHolidayWidget",
                    b"Label/UxmlSerializedData",
                    b"TacticalPlannerCollapsablePitchesSingle",
                )
            ):
                try:
                    t = obj.read_typetree()
                except Exception:
                    continue
                t_name = t.get("m_Name", "")
                for r in t.get("references", {}).get("RefIds", []):
                    cls = r.get("type", {}).get("class", "")
                    if cls == "BindingRemapper/UxmlSerializedData" and t_name == "GoOnHolidayWidget" and tpl_remapper is None:
                        tpl_remapper = copy.deepcopy(r)
                    elif cls == "BindingVariables/UxmlSerializedData" and t_name == "GoOnHolidayWidget" and tpl_vars is None:
                        tpl_vars = copy.deepcopy(r)
                    elif cls == "BindingSetter/UxmlSerializedData" and t_name == "GoOnHolidayWidget" and tpl_setter is None:
                        tpl_setter = copy.deepcopy(r)
                    elif cls == "SIEnabled/UxmlSerializedData" and t_name == "GoOnHolidayWidget" and r.get("rid") == 1038 and tpl_enabled is None:
                        tpl_enabled = copy.deepcopy(r)
                    elif cls == "SIButton/UxmlSerializedData" and t_name == "GoOnHolidayCard" and r.get("rid") == 1012 and tpl_button is None:
                        tpl_button = copy.deepcopy(r)
                    elif cls == "Label/UxmlSerializedData" and tpl_label is None:
                        tpl_label = copy.deepcopy(r)
                    elif cls == "SIText/UxmlSerializedData" and tpl_sitext is None:
                        tpl_sitext = copy.deepcopy(r)
                    elif cls == "SIStyleSetter/UxmlSerializedData" and tpl_stylesetter is None:
                        tpl_stylesetter = copy.deepcopy(r)
                    elif cls == "BindableSwitchElement/UxmlSerializedData" and tpl_switch is None:
                        tpl_switch = copy.deepcopy(r)

    assert len(objs) == 3, f"Missing target VTAs: found {list(objs.keys())}"
    assert all(
        x is not None
        for x in (
            tpl_remapper,
            tpl_vars,
            tpl_setter,
            tpl_enabled,
            tpl_button,
            tpl_label,
            tpl_sitext,
            tpl_stylesetter,
            tpl_switch,
        )
    )

    def make_label_pair(rid_el: int, rid_data: int, parent_rid: int, elem_id: int, text: str, classes: list[str]):
        el = make_ve_asset(rid_el, parent_rid, elem_id, "UnityEngine.UIElements.Label", classes, rid_data, [])
        data = copy.deepcopy(tpl_label)
        data["rid"] = rid_data
        d = data["data"]
        d["uxmlAssetId"] = elem_id
        d["name"] = ""
        d["name_UxmlAttributeFlags"] = 0
        d["pickingMode"] = 1  # Ignore (pass clicks to parent SIButton)
        d["pickingMode_UxmlAttributeFlags"] = 1
        d["text"] = text
        d["text_UxmlAttributeFlags"] = 1
        return el, data

    def make_sitext_tid_pair(
        rid_el: int, rid_data: int, parent_rid: int, elem_id: int, game_id: int, fallback: str, classes: list[str]
    ):
        el = make_ve_asset(rid_el, parent_rid, elem_id, "SI.Bindable.SIText", classes, rid_data, [])
        data = copy.deepcopy(tpl_sitext)
        data["rid"] = rid_data
        d = data["data"]
        d["uxmlAssetId"] = elem_id
        d["name"] = ""
        d["name_UxmlAttributeFlags"] = 0
        d["pickingMode"] = 1
        d["pickingMode_UxmlAttributeFlags"] = 1
        d["text"] = ""
        d["text_UxmlAttributeFlags"] = 0
        d["TextCase"] = 0
        d["DebugDisplay"] = fallback
        d["TextBinding"] = {
            "m_kind": 2,
            "m_direct": {"Path": {"m_path": ""}, "Nullable": 0},
            "m_visualFunction": {
                "m_target": {"m_guid": "eae2be944eee9e2449baef416111a087"},
                "m_inputs": {
                    "m_variable": {"m_argumentBytes": build_translation_arg_bytes(game_id, fallback)}
                },
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            },
        }
        d["TextBinding_UxmlAttributeFlags"] = 1
        return el, data

    def make_clean_button(
        rid_el: int,
        rid_data: int,
        parent_rid: int,
        elem_id: int,
        name: str,
        classes: list[str],
        child_rid: int,
        events_bytes: list[int],
        hover_binding_path: str = "",
    ):
        el = make_ve_asset(rid_el, parent_rid, elem_id, "SI.Bindable.SIButton", classes, rid_data, [child_rid])
        data = copy.deepcopy(tpl_button)
        data["rid"] = rid_data
        d = data["data"]
        d["uxmlAssetId"] = elem_id
        d["name"] = name
        d["name_UxmlAttributeFlags"] = 1
        d["text"] = ""
        d["text_UxmlAttributeFlags"] = 0
        d["StaticText"] = ""
        d["StaticText_UxmlAttributeFlags"] = 0
        d["BindTextFunction"] = {
            "m_target": {"m_guid": ""},
            "m_inputs": {"m_variable": {"m_argumentBytes": []}},
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        }
        d["BindTextFunction_UxmlAttributeFlags"] = 0
        d["Events"] = {"m_bytes": events_bytes}
        d["Events_UxmlAttributeFlags"] = 1
        d["RightClickEvents"] = {"m_bytes": []}
        d["RightClickEvents_UxmlAttributeFlags"] = 0
        if hover_binding_path:
            d["HoverBinding"] = {"m_path": hover_binding_path}
            d["HoverBinding_UxmlAttributeFlags"] = 1
            d["TriggerHoverBindingWhenFocused"] = 1
            d["TriggerHoverBindingWhenFocused_UxmlAttributeFlags"] = 1
        else:
            d["HoverBinding"] = {"m_path": ""}
            d["HoverBinding_UxmlAttributeFlags"] = 0
            d["TriggerHoverBindingWhenFocused"] = 0
            d["TriggerHoverBindingWhenFocused_UxmlAttributeFlags"] = 0
        return el, data

    # =========================================================================
    # VTA 1: SecondaryNavigationBar — Left Quick Advance Bar (7D | 30D | Next Fixture)
    #   BindingRemapper (holiday -> human.GoOnHoliday)
    #     -> BindingVariables (hm_hov_7d, hm_hov_30d, hm_hov_match)
    #       -> BindingSetter (GUID 5116d1ee... pre-sets holiday.ReturnDateType on hover!)
    #         -> SIEnabled (holiday.CanConfirm — hydrates human.GoOnHoliday!)
    #           -> [7D] [30D] [NEXT FIXTURE]
    # =========================================================================
    t_sec = trees[PID_SECNAV]
    refs = t_sec["references"]["RefIds"]
    rid = max(r["rid"] for r in refs) + 10

    r_bar_el, r_bar_data = rid, rid + 1
    r_vars_el, r_vars_data = rid + 2, rid + 3
    r_set_el, r_set_data = rid + 4, rid + 5
    r_en_el, r_en_data = rid + 6, rid + 7
    r_7d_el, r_7d_data, r_7d_lbl_el, r_7d_lbl_data = rid + 8, rid + 9, rid + 10, rid + 11
    r_30d_el, r_30d_data, r_30d_lbl_el, r_30d_lbl_data = rid + 12, rid + 13, rid + 14, rid + 15
    r_m_el, r_m_data, r_m_lbl_el, r_m_lbl_data = rid + 16, rid + 17, rid + 18, rid + 19

    row_cls = ["row-direction-normal", "align-items-center", "flex-no-shrink-class"]

    bar_el = make_ve_asset(
        r_bar_el, 1003, 710270001, "SI.Bindable.BindingRemapper",
        ["hm-qa-bar"] + row_cls,
        r_bar_data, [r_vars_el],
    )
    bar_data = copy.deepcopy(tpl_remapper)
    bar_data["rid"] = r_bar_data
    bar_data["data"]["uxmlAssetId"] = 710270001
    bar_data["data"]["name"] = "hm-qa-bar"
    bar_data["data"]["name_UxmlAttributeFlags"] = 1
    bar_data["data"]["Mappings"] = [{
        "m_serialisedType": 0,
        "from": "holiday",
        "to": {"m_path": "human.GoOnHoliday"},
        "type": {"id": 1196378226},
    }]
    bar_data["data"]["Mappings_UxmlAttributeFlags"] = 1

    vars_el = make_ve_asset(
        r_vars_el, r_bar_el, 710270005, "SI.Bindable.BindingVariables",
        row_cls, r_vars_data, [r_set_el],
    )
    vars_data = copy.deepcopy(tpl_vars)
    vars_data["rid"] = r_vars_data
    vars_data["data"]["uxmlAssetId"] = 710270005
    vars_data["data"]["name"] = "hm-qa-vars"
    vars_data["data"]["name_UxmlAttributeFlags"] = 1
    vars_data["data"]["ValueVariables"] = [
        {"m_name": "hm_hov_7d", "m_scopeValue": {"m_serializedData": "Bool|0|"}},
        {"m_name": "hm_hov_30d", "m_scopeValue": {"m_serializedData": "Bool|0|"}},
        {"m_name": "hm_hov_match", "m_scopeValue": {"m_serializedData": "Bool|0|"}},
    ]
    vars_data["data"]["ReferenceVariables"] = []
    vars_data["data"]["ValueVariables_UxmlAttributeFlags"] = 1
    vars_data["data"]["ReferenceVariables_UxmlAttributeFlags"] = 0

    set_el = make_ve_asset(
        r_set_el, r_vars_el, 710270006, "SI.Bindable.BindingSetter",
        row_cls, r_set_data, [r_en_el],
    )
    set_data = copy.deepcopy(tpl_setter)
    set_data["rid"] = r_set_data
    set_data["data"]["uxmlAssetId"] = 710270006
    set_data["data"]["name"] = "hm-qa-setter"
    set_data["data"]["name_UxmlAttributeFlags"] = 1
    set_data["data"]["ValueVariables"] = []
    set_data["data"]["ReferenceVariables"] = []
    set_data["data"]["ValueVariables_UxmlAttributeFlags"] = 0
    set_data["data"]["ReferenceVariables_UxmlAttributeFlags"] = 0
    set_data["data"]["BindFunction"] = [
        {
            "m_target": {"m_guid": "5116d1eea3b6b50438201e93682cd198"},
            "m_inputs": {
                "m_variable": {
                    "m_argumentBytes": build_bool_cond_setter_args("const.Zero", "holiday.ReturnDateType", "hm_hov_7d")
                }
            },
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        },
        {
            "m_target": {"m_guid": "5116d1eea3b6b50438201e93682cd198"},
            "m_inputs": {
                "m_variable": {
                    "m_argumentBytes": build_bool_cond_setter_args("const.One", "holiday.ReturnDateType", "hm_hov_30d")
                }
            },
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        },
        {
            "m_target": {"m_guid": "5116d1eea3b6b50438201e93682cd198"},
            "m_inputs": {
                "m_variable": {
                    "m_argumentBytes": build_bool_cond_setter_args("const.Two", "holiday.ReturnDateType", "hm_hov_match")
                }
            },
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        },
    ]
    set_data["data"]["BindFunction_UxmlAttributeFlags"] = 1

    en_el = make_ve_asset(
        r_en_el, r_set_el, 710270007, "SI.Bindable.SIEnabled",
        row_cls, r_en_data, [r_7d_el, r_30d_el, r_m_el],
    )
    en_data = copy.deepcopy(tpl_enabled)
    en_data["rid"] = r_en_data
    en_data["data"]["uxmlAssetId"] = 710270007
    en_data["data"]["name"] = "hm-qa-enabled"
    en_data["data"]["name_UxmlAttributeFlags"] = 1
    en_data["data"]["InvertDirectBinding"] = 0
    en_data["data"]["InvertDirectBinding_UxmlAttributeFlags"] = 1
    en_data["data"]["IgnoreDisabledOpacity"] = 0
    en_data["data"]["Binding"] = {
        "m_kind": 1,
        "m_direct": {"Path": {"m_path": "holiday.CanConfirm"}, "Nullable": 0},
        "m_visualFunction": {
            "m_target": {"m_guid": ""},
            "m_inputs": {"m_variable": {"m_argumentBytes": []}},
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        },
    }
    en_data["data"]["Binding_UxmlAttributeFlags"] = 1

    b7_el, b7_data = make_clean_button(
        r_7d_el, r_7d_data, r_en_el, 710270002, "hm-qa-7d", ["hm-qa-btn", "hm-qa-7d"], r_7d_lbl_el,
        build_quick_holiday_events("const.Zero"),
        hover_binding_path="hm_hov_7d",
    )
    l7_el, l7_data = make_label_pair(r_7d_lbl_el, r_7d_lbl_data, r_7d_el, 710270012, "7D", ["hm-qa-label"])

    b30_el, b30_data = make_clean_button(
        r_30d_el, r_30d_data, r_en_el, 710270003, "hm-qa-30d", ["hm-qa-btn", "hm-qa-30d"], r_30d_lbl_el,
        build_quick_holiday_events("const.One"),
        hover_binding_path="hm_hov_30d",
    )
    l30_el, l30_data = make_label_pair(r_30d_lbl_el, r_30d_lbl_data, r_30d_el, 710270013, "30D", ["hm-qa-label"])

    bm_el, bm_data = make_clean_button(
        r_m_el, r_m_data, r_en_el, 710270004, "hm-qa-match", ["hm-qa-btn", "hm-qa-match"], r_m_lbl_el,
        build_quick_holiday_events("const.Two"),
        hover_binding_path="hm_hov_match",
    )
    # Clean TranslationID 12071 ("NEXT FIXTURE" -> Turkish "SONRAKİ MAÇ", zero {string#1}!)
    lm_el, lm_data = make_sitext_tid_pair(
        r_m_lbl_el, r_m_lbl_data, r_m_el, 710270014, 12071, "NEXT FIXTURE", ["hm-qa-label"],
    )

    for r in refs:
        if r.get("rid") == 1003:
            ch = r["data"]["m_Children"]
            idx = next(i for i, c in enumerate(ch) if c["rid"] == 1014)
            ch.insert(idx + 1, {"rid": r_bar_el})
            break
    refs.extend([
        bar_el, bar_data,
        vars_el, vars_data,
        set_el, set_data,
        en_el, en_data,
        b7_el, b7_data, l7_el, l7_data,
        b30_el, b30_data, l30_el, l30_data,
        bm_el, bm_data, lm_el, lm_data,
    ])
    objs[PID_SECNAV].save_typetree(t_sec)

    # =========================================================================
    # VTA 2: TacticalPlannerCollapsablePitchesSingle — hm_pitch_idx + 5 SIStyleSetters
    # =========================================================================
    t_ps = trees[PID_PITCH_SINGLE]
    ps_refs = t_ps["references"]["RefIds"]
    ps_by_rid = {r["rid"]: r for r in ps_refs}

    # Add session-persistent hm_pitch_idx (0 = FM Default, 1..5 = 5 Hollyman grass turfs) to [1009] BindingVariables
    s1009_rid = ps_by_rid[1009]["data"]["m_SerializedData"]["rid"]
    ps_by_rid[s1009_rid]["data"]["ValueVariables"].append({
        "m_name": "hm_pitch_idx",
        "m_scopeValue": {"m_serializedData": "Int|0|(Session,Implicit,{hm_pitch_idx},{hm_pitch_idx})"},
    })

    # Chain 5 SIStyleSetters between [1017] and [1021] (collapse-switch)
    ps_rid = max(r["rid"] for r in ps_refs) + 10
    chain_els = []
    parent_r = 1017
    for idx_val in range(1, 6):
        el_rid = ps_rid
        dt_rid = ps_rid + 1
        ps_rid += 2
        next_child = el_rid + 2 if idx_val < 5 else 1021
        eid = 710271000 + idx_val
        s_el = make_ve_asset(
            el_rid, parent_r, eid, "SI.Bindable.SIStyleSetter", ["flex-grow-class"], dt_rid, [next_child]
        )
        s_data = copy.deepcopy(tpl_stylesetter)
        s_data["rid"] = dt_rid
        sd = s_data["data"]
        sd["uxmlAssetId"] = eid
        sd["name"] = f"hm-pitch-style-{idx_val}"
        sd["name_UxmlAttributeFlags"] = 1
        sd["BindFunction"] = {
            "m_target": {"m_guid": "140747f179a528b4b9e2447e9eb7122f"},
            "m_inputs": {
                "m_variable": {
                    "m_argumentBytes": build_int_eq_style_args("hm_pitch_idx", idx_val, f"hm-pitch-{idx_val}", "")
                }
            },
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        }
        sd["BindFunction_UxmlAttributeFlags"] = 1
        chain_els.extend([s_el, s_data])
        if idx_val == 1:
            # Reparent [1017] -> first style setter
            ps_by_rid[1017]["data"]["m_Children"] = [{"rid": el_rid}]
        parent_r = el_rid
    # Update [1021]'s m_Parent to last style setter
    ps_by_rid[1021]["data"]["m_Parent"] = {"rid": parent_r}
    ps_refs.extend(chain_els)
    objs[PID_PITCH_SINGLE].save_typetree(t_ps)

    # =========================================================================
    # VTA 3: TacticalPlannerTeamShapePitchHeader — Cyclic Pitch Button right before «
    # =========================================================================
    t_ph = trees[PID_PITCH_HEADER]
    ph_refs = t_ph["references"]["RefIds"]
    ph_by_rid = {r["rid"]: r for r in ph_refs}

    # Add optional hm_pitch_idx parameter to [1001] BindingExpect so it inherits from Single
    s1001_rid = ph_by_rid[1001]["data"]["m_SerializedData"]["rid"]
    ph_by_rid[s1001_rid]["data"]["Parameters"].append({
        "m_serialisedType": 0,
        "name": "hm_pitch_idx",
        "type": {"id": 0},
        "isOptional": 1,
        "defaultValue": {
            "m_kind": 0,
            "Path": {"m_path": ""},
            "m_scopeValue": {"m_serializedData": ""},
        },
    })

    ph_rid = max(r["rid"] for r in ph_refs) + 10
    sw_el_rid = ph_rid
    sw_data_rid = ph_rid + 1
    ph_rid += 2

    # 6 cyclic states: 0 (FM) -> 1 (1/5) -> 2 (2/5) -> 3 (3/5) -> 4 (4/5) -> 5 (5/5) -> 0 (FM)
    STATES = [
        ("FM", "const.One", ["hm-pitch-btn"]),
        ("1/5", "const.Two", ["hm-pitch-btn", "hm-pitch-btn-active"]),
        ("2/5", "const.Three", ["hm-pitch-btn", "hm-pitch-btn-active"]),
        ("3/5", "const.Four", ["hm-pitch-btn", "hm-pitch-btn-active"]),
        ("4/5", "const.Five", ["hm-pitch-btn", "hm-pitch-btn-active"]),
        ("5/5", "const.Zero", ["hm-pitch-btn", "hm-pitch-btn-active"]),
    ]
    sw_children = []
    ph_new = []
    for idx_val, (lbl_text, next_const, btn_classes) in enumerate(STATES):
        b_el_rid, b_dt_rid = ph_rid, ph_rid + 1
        l_el_rid, l_dt_rid = ph_rid + 2, ph_rid + 3
        ph_rid += 4
        sw_children.append(b_el_rid)
        b_el, b_dt = make_clean_button(
            b_el_rid, b_dt_rid, sw_el_rid, 710272010 + idx_val, f"hm-pitch-btn-{idx_val}",
            btn_classes, l_el_rid, build_set_datastore_event(next_const, "hm_pitch_idx"),
        )
        l_el, l_dt = make_label_pair(
            l_el_rid, l_dt_rid, b_el_rid, 710272020 + idx_val, lbl_text, ["hm-pitch-btn-label"]
        )
        ph_new.extend([b_el, b_dt, l_el, l_dt])

    sw_el = make_ve_asset(
        sw_el_rid, 1005, 710272001, "SI.Bindable.BindableSwitchElement",
        ["hm-pitch-switch"], sw_data_rid, sw_children,
    )
    sw_data = copy.deepcopy(tpl_switch)
    sw_data["rid"] = sw_data_rid
    swd = sw_data["data"]
    swd["uxmlAssetId"] = 710272001
    swd["name"] = "hm-pitch-switch"
    swd["name_UxmlAttributeFlags"] = 1
    swd["AlwaysInstantiate"] = 0
    swd["VisibilityType"] = 0
    swd["BindDirectAsMask"] = 0
    swd["InvertDirectBinding"] = 0
    swd["Binding"] = {
        "m_kind": 1,
        "m_direct": {"Path": {"m_path": "hm_pitch_idx"}, "Nullable": 0},
        "m_visualFunction": {
            "m_target": {"m_guid": ""},
            "m_inputs": {"m_variable": {"m_argumentBytes": []}},
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        },
    }
    swd["Binding_UxmlAttributeFlags"] = 1

    # Insert hm-pitch-switch into [1005] RHS right BEFORE [1010] (collapse « button)
    rhs_children = ph_by_rid[1005]["data"]["m_Children"]
    c1010_idx = next(i for i, c in enumerate(rhs_children) if c["rid"] == 1010)
    rhs_children.insert(c1010_idx, {"rid": sw_el_rid})
    ph_refs.extend([sw_el, sw_data] + ph_new)
    objs[PID_PITCH_HEADER].save_typetree(t_ph)

    # =========================================================================
    # 4. Save bundle in memory, reload via UnityPy to verify 100% integrity & emit delta
    # =========================================================================
    patched_bundle_bytes = env.file.save(packer="lz4")
    verify_env = UnityPy.load(patched_bundle_bytes)
    target_meta = [
        (PID_SECNAV, "SecondaryNavigationBar"),
        (PID_PITCH_SINGLE, "TacticalPlannerCollapsablePitchesSingle"),
        (PID_PITCH_HEADER, "TacticalPlannerTeamShapePitchHeader"),
    ]
    patches_out = []
    total_inserted = 0

    for pid, expected_name in target_meta:
        found = None
        for obj in verify_env.objects:
            if obj.type.name == "MonoBehaviour" and obj.path_id == pid:
                found = obj
                break
        assert found is not None, f"Reload missing {expected_name}"
        vt = found.read_typetree()
        assert vt["m_Name"] == expected_name
        patched_raw = bytes(found.get_raw_data())
        orig_raw = orig_raws[pid]
        assert len(patched_raw) > len(orig_raw), f"{expected_name} size did not grow"
        ops = make_delta(orig_raw, patched_raw)
        assert apply_delta(orig_raw, ops) == patched_raw, f"Delta verification failed for {expected_name}"
        ins = sum(len(base64.b64decode(o["data"])) for o in ops if o["op"] == "insert")
        total_inserted += ins
        orig_sha = hashlib.sha256(orig_raw).hexdigest()
        patched_sha = hashlib.sha256(patched_raw).hexdigest()
        print(f"[OK] {expected_name}: {len(orig_raw)} -> {len(patched_raw)} bytes (+{ins} inserted bytes, {len(ops)} ops)")
        patches_out.append({
            "assetName": expected_name,
            "pathId": pid,
            "originalSha256": orig_sha,
            "patchedSha256": patched_sha,
            "originalSize": len(orig_raw),
            "patchedSize": len(patched_raw),
            "ops": ops,
        })

    DELTA_OUT.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "schema": 2,
        "format": "hm-vta-delta-v2",
        "bundle": BUNDLE_NAME,
        "patches": patches_out,
    }
    DELTA_OUT.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(f"[OK] Wrote 3-VTA clean-room delta: {DELTA_OUT} ({DELTA_OUT.stat().st_size} bytes, {total_inserted} total inserted bytes, 0 SI assets)")


if __name__ == "__main__":
    main()
