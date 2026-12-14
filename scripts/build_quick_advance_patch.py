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
VANILLA_TILES_BUNDLE = Path(
    r"D:\FM27 YEDEK\YEDEK KLASÖRÜ\StandaloneWindows64\ui-tileslayouts_assets_all.bundle"
)
VANILLA_GLOBAL_BUNDLE = Path(
    r"D:\FM27 YEDEK\YEDEK KLASÖRÜ\StandaloneWindows64\ui-visualtreeassets_assets_globalvisualtreeassetpreload.bundle"
)
REPO_ROOT = Path(__file__).resolve().parent.parent
DELTA_OUT = REPO_ROOT / "skin" / "hollyman-27" / "patches" / "hm-quick-advance.json"
BUNDLE_NAME = "ui-visualtreeassets_assets_gameworldvisualtreeassetpreload.bundle"
TILES_BUNDLE_NAME = "ui-tileslayouts_assets_all.bundle"
GLOBAL_BUNDLE_NAME = "ui-visualtreeassets_assets_globalvisualtreeassetpreload.bundle"

PID_SECNAV = 4643068090026484269
PID_PITCH_SINGLE = -4411574370150944845
PID_PITCH_HEADER = -3533848660192749266
PID_PORTAL_ADAPTIVE = 1519143939276111167
PID_TACTICS_POS_COMBINED = 3127595210179668386
PID_TACTICS_POS_DETAILED = -8273082868742719783
PID_POS_IND_DETAILS = 1476694543497088899

# Read-only vanilla template donor PIDs inside gameworld bundle
PID_DONOR_FOOT = -5437431291110402161
PID_DONOR_SUIT_BAR = 1776223582980073139
PID_DONOR_UPCOMING = -6419161800390734164
PID_DONOR_FILLED_LG = 3459218861556982842

PID_PORTAL_LARGE = 4144768012324290304
PID_PORTAL_MEDIUM = 4841405723422986869
PID_PORTAL_SMALL = -7158910139791183268

PID_CAL_FIX_LARGE = 4311903997157031830
PID_CAL_FIX_STANDARD = 2354905441855563899
PID_CAL_FIX_SMALL = 2289734037671929422

PID_CAL_CARD_MAX = 38384231140656066
PID_CAL_CARD_MIN = -2061930755644103522
PID_GLOBAL_TEMPLATES = -9211596620732837621

# 22 Club Broadcast TV Channel Bugs (exact FM27 Club UniqueIds)
TV_CHANNEL_CLUBS: list[tuple[str, int]] = [
    ("fenerbahce", 1870),
    ("galatasaray", 1871),
    ("besiktas", 1866),
    ("bursaspor", 1867),
    ("real-madrid", 1736),
    ("barcelona", 1708),
    ("man-utd", 680),
    ("liverpool", 676),
    ("chelsea", 630),
    ("arsenal", 602),
    ("juventus", 1139),
    ("ac-milan", 1099),
    ("inter", 1135),
    ("benfica", 1487),
    ("porto", 1478),
    ("sporting-cp", 1489),
    ("celtic", 1569),
    ("rangers", 1570),
    ("lyon", 865),
    ("bayern", 915),
    ("al-ahly", 106756),
    ("zamalek", 106755),
]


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


def build_dyn_kit_image_args(
    object_data_path: str, resource_type: int, kit_type: str, use_default: bool = False
) -> list[int]:
    """
    Build VisualArg stream for DynamicReferenceToAddressableID (GUID 6579775e848422d42a8a5ab277ded932):
      1) BindingPath(object_data_path)
      2) Enum FM.Graphics.GraphicsUtils+ResourceType (6 = Kit2D -> graphics/pictures/team/<id>/kits/<kit_type>)
      3) String(kit_type)
      4) Boolean(use_default)
    """
    def pack_arg(type_name: bytes, payload: bytes) -> bytes:
        body = bytes([len(type_name)]) + type_name + payload
        return struct.pack("<I", len(body)) + body

    od_b = object_data_path.encode("ascii")
    kt_b = kit_type.encode("ascii")
    a1 = pack_arg(
        b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]",
        bytes([1, len(od_b)]) + od_b,
    )
    a2 = pack_arg(
        b"SI.VisualScripting.EnumVisualArg`1[FM.Graphics.GraphicsUtils+ResourceType]",
        struct.pack("<I", resource_type),
    )
    a3 = pack_arg(b"SI.VisualScripting.StringVisualArg", bytes([1, len(kt_b)]) + kt_b)
    a4 = pack_arg(b"SI.VisualScripting.BooleanVisualArg", bytes([1 if use_default else 0]))
    return list(bytes([4]) + a1 + a2 + a3 + a4)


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


def build_condition_progress_args(binding_path: str) -> list[int]:
    """
    Build 7-arg VisualArg stream for SIProgressBar (GUID 63f4210baba97a94ca3a7a4985e77e1a):
      1) BindingKeyVisualArg(0)
      2) AssetReferenceVisualArg(256d604ac1ad51a4eaf752c77ba39ef6 -> RawConditionDataCollection)
      3) StringVisualArg("IconSmallStyle")
      4) SingleVisualArg(0.0)
      5) SingleVisualArg(100.0)
      6) BooleanVisualArg(false)
      7) BindingPath(binding_path)
    """
    def pack_arg(type_name: bytes, payload: bytes) -> bytes:
        body = bytes([len(type_name)]) + type_name + payload
        return struct.pack("<I", len(body)) + body

    bp = binding_path.encode("ascii")
    guid = b"256d604ac1ad51a4eaf752c77ba39ef6"
    col = b"IconSmallStyle"
    a1 = pack_arg(b"SI.Bindable.BindingKeyVisualArg", bytes([0]))
    a2 = pack_arg(b"SI.VisualScripting.AssetReferenceVisualArg", bytes([len(guid)]) + guid + bytes([1, 0, 1, 0]))
    a3 = pack_arg(b"SI.VisualScripting.StringVisualArg", bytes([1, len(col)]) + col)
    a4 = pack_arg(b"SI.VisualScripting.SingleVisualArg", struct.pack("<f", 0.0))
    a5 = pack_arg(b"SI.VisualScripting.SingleVisualArg", struct.pack("<f", 100.0))
    a6 = pack_arg(b"SI.VisualScripting.BooleanVisualArg", bytes([0]))
    a7 = pack_arg(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]", bytes([1, len(bp)]) + bp)
    return list(bytes([7]) + a1 + a2 + a3 + a4 + a5 + a6 + a7)


def build_int_range_style_args(binding_path: str, collection_guid: str, column_name: str) -> list[int]:
    """
    Build 3-arg VisualArg stream for SIStyleSetter (GUID e930251618f03ce409af91c288df22bb):
      1) BindingPath(binding_path)
      2) AssetReferenceVisualArg(collection_guid -> e.g. FootednessDataCollection 106526b643a418c4c8e20bbdcd5ca56d)
      3) StringVisualArg(column_name -> e.g. "XXLLeftImage" / "XXLRightImage")
    Attaches strength-strong / strength-weak / strength-unused USS class dynamically.
    """
    def pack_arg(type_name: bytes, payload: bytes) -> bytes:
        body = bytes([len(type_name)]) + type_name + payload
        return struct.pack("<I", len(body)) + body

    bp = binding_path.encode("ascii")
    guid = collection_guid.encode("ascii")
    col = column_name.encode("ascii")
    a1 = pack_arg(b"SI.VisualScripting.GenericVisualArg`1[SI.Bindable.BindingPath]", bytes([1, len(bp)]) + bp)
    a2 = pack_arg(b"SI.VisualScripting.AssetReferenceVisualArg", bytes([len(guid)]) + guid + bytes([1, 0, 1, 0]))
    a3 = pack_arg(b"SI.VisualScripting.StringVisualArg", bytes([1, len(col)]) + col)
    return list(bytes([3]) + a1 + a2 + a3)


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
    tpl_siimage = None

    objs = {}
    trees = {}
    orig_raws = {}
    donor_trees = {}

    target_gw_pids = (
        PID_SECNAV,
        PID_PITCH_SINGLE,
        PID_PITCH_HEADER,
        PID_PORTAL_ADAPTIVE,
        PID_TACTICS_POS_COMBINED,
        PID_TACTICS_POS_DETAILED,
        PID_POS_IND_DETAILS,
    )
    donor_gw_pids = (
        PID_DONOR_FOOT,
        PID_DONOR_SUIT_BAR,
        PID_DONOR_UPCOMING,
        PID_DONOR_FILLED_LG,
    )

    for obj in env.objects:
        if obj.type.name != "MonoBehaviour":
            continue
        if obj.path_id in target_gw_pids:
            objs[obj.path_id] = obj
            orig_raws[obj.path_id] = bytes(obj.get_raw_data())
            trees[obj.path_id] = obj.read_typetree()
        elif obj.path_id in donor_gw_pids:
            donor_trees[obj.path_id] = obj.read_typetree()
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
            or tpl_siimage is None
        ):
            if any(
                k in raw
                for k in (
                    b"GoOnHolidayCard",
                    b"GoOnHolidayWidget",
                    b"Label/UxmlSerializedData",
                    b"TacticalPlannerCollapsablePitchesSingle",
                    b"SIImage/UxmlSerializedData",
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
                    elif cls == "SIImage/UxmlSerializedData" and tpl_siimage is None:
                        tpl_siimage = copy.deepcopy(r)

    assert len(objs) == len(target_gw_pids), f"Missing target VTAs: found {list(objs.keys())}"
    assert len(donor_trees) == len(donor_gw_pids), f"Missing donor VTAs: found {list(donor_trees.keys())}"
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
            tpl_siimage,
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
    # VTA 4: PortalAdaptiveContentBlock — Clean-Room Retro FEA TV + News/Table
    # =========================================================================
    t_pa = trees[PID_PORTAL_ADAPTIVE]
    pa_refs = t_pa["references"]["RefIds"]
    pa_by_rid = {r["rid"]: r for r in pa_refs}

    # Register MatchPreviewCardHeader & CompetitionSiteFixturesTile_4x6 in m_Usings (Addressables GUIDs from vanilla)
    if not any(u.get("alias") == "MatchPreviewCardHeader" for u in t_pa["m_Usings"]):
        t_pa["m_Usings"].append({
            "alias": "MatchPreviewCardHeader",
            "path": "e5a1489ba47a2a8458e1e395882462a8",
            "asset": {"m_FileID": 0, "m_PathID": 0},
        })
    if not any(u.get("alias") == "CompetitionSiteFixturesTile_4x6" for u in t_pa["m_Usings"]):
        t_pa["m_Usings"].append({
            "alias": "CompetitionSiteFixturesTile_4x6",
            "path": "9851305a2eb81b94babe789da041ef4a",
            "asset": {"m_FileID": 0, "m_PathID": 0},
        })

    # Extract clean VisualElement/UxmlSerializedData & TemplateContainer/UxmlSerializedData from vanilla PortalAdaptiveContentBlock
    tpl_ve = copy.deepcopy(pa_by_rid[pa_by_rid[1008]["data"]["m_SerializedData"]["rid"]])
    tpl_tmpl_el = copy.deepcopy(pa_by_rid[1076])
    tpl_tmpl_data = copy.deepcopy(pa_by_rid[pa_by_rid[1076]["data"]["m_SerializedData"]["rid"]])

    # 1) Remove News ([1020]) & FixtureSchedule ([1021] EmployedOnly) from LHS ([1016]);
    #    League Fixtures (CompetitionSiteFixturesTile_4x6 bound to `comp`) will be placed in LHS below.
    pa_by_rid[1016]["data"]["m_Children"] = []
    # 2) Remove PlayerStats ([1045]) from Employed ([1032]) so LeagueTable fills bottom-right
    pa_by_rid[1032]["data"]["m_Children"] = [
        c for c in pa_by_rid[1032]["data"]["m_Children"] if c["rid"] != 1045
    ]
    # 3) Clear hardcoded 600px inline height on LeagueTable ([1065])
    pa_by_rid[1065]["data"]["m_RuleIndex"] = -1

    # 4) Turn [1008] into vertical stage (.hm-portal-stage) and tag [1014] as .hm-portal-bottom-row
    pa_by_rid[1008]["data"]["m_Classes"] = ["hm-portal-stage"]
    if "hm-portal-bottom-row" not in pa_by_rid[1014]["data"]["m_Classes"]:
        pa_by_rid[1014]["data"]["m_Classes"].append("hm-portal-bottom-row")

    def make_ve_pair(
        rid_el: int,
        rid_data: int,
        parent_rid: int,
        elem_id: int,
        name: str,
        classes: list[str],
        children: list[int],
        ignore_picking: bool = False,
    ):
        el = make_ve_asset(
            rid_el, parent_rid, elem_id, "UnityEngine.UIElements.VisualElement", classes, rid_data, children
        )
        data = copy.deepcopy(tpl_ve)
        data["rid"] = rid_data
        d = data["data"]
        d["uxmlAssetId"] = elem_id
        d["name"] = name
        d["name_UxmlAttributeFlags"] = 1 if name else 0
        d["pickingMode"] = 1 if ignore_picking else 0
        d["pickingMode_UxmlAttributeFlags"] = 1 if ignore_picking else 0
        return el, data

    pa_rid = max(r["rid"] for r in pa_refs) + 20
    pa_new: list[dict] = []

    def alloc2() -> tuple[int, int]:
        nonlocal pa_rid
        a, b = pa_rid, pa_rid + 1
        pa_rid += 2
        return a, b

    r_stage_el, r_stage_dt = alloc2()
    r_shell_el, r_shell_dt = alloc2()
    r_clip_el, r_clip_dt = alloc2()
    r_fix_remap_el, r_fix_remap_dt = alloc2()
    r_fix_sw_el, r_fix_sw_dt = alloc2()
    r_standby_el, r_standby_dt = alloc2()
    r_standby_lbl_el, r_standby_lbl_dt = alloc2()
    r_match_el, r_match_dt = alloc2()
    r_stad_remap_el, r_stad_remap_dt = alloc2()
    r_stad_img_el, r_stad_img_dt = alloc2()
    r_card_el, r_card_dt = alloc2()
    r_bug_anc_el, r_bug_anc_dt = alloc2()
    r_club_remap_el, r_club_remap_dt = alloc2()
    r_bug_logo_el, r_bug_logo_dt = alloc2()
    r_bezel_el, r_bezel_dt = alloc2()
    r_lfix_el, r_lfix_dt = alloc2()

    # Chain 22 native SIStyleSetters for club TV channel corner bugs (hm_club.UniqueId == <uid>)
    first_setter_rid = pa_rid
    setter_parent = r_club_remap_el
    setter_chain: list[dict] = []
    for idx_ch, (slug, club_uid) in enumerate(TV_CHANNEL_CLUBS):
        s_el_rid, s_dt_rid = alloc2()
        next_child_rid = pa_rid if idx_ch < len(TV_CHANNEL_CLUBS) - 1 else r_bug_logo_el
        eid = 710275100 + idx_ch
        s_el = make_ve_asset(
            s_el_rid,
            setter_parent,
            eid,
            "SI.Bindable.SIStyleSetter",
            ["hm-tv-bug-setter"],
            s_dt_rid,
            [next_child_rid],
        )
        s_dt = copy.deepcopy(tpl_stylesetter)
        s_dt["rid"] = s_dt_rid
        sd = s_dt["data"]
        sd["uxmlAssetId"] = eid
        sd["name"] = f"hm-tv-setter-{slug}"
        sd["name_UxmlAttributeFlags"] = 1
        sd["pickingMode"] = 1
        sd["pickingMode_UxmlAttributeFlags"] = 1
        sd["BindFunction"] = {
            "m_target": {"m_guid": "140747f179a528b4b9e2447e9eb7122f"},
            "m_inputs": {
                "m_variable": {
                    "m_argumentBytes": build_int_eq_style_args(
                        "hm_club.UniqueId", club_uid, f"hm-tv-ch-{slug}", ""
                    )
                }
            },
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        }
        sd["BindFunction_UxmlAttributeFlags"] = 1
        setter_chain.extend([s_el, s_dt])
        setter_parent = s_el_rid

    # Assemble FEA TV tree
    pa_new.extend(make_ve_pair(r_stage_el, r_stage_dt, 1008, 710275001, "hm-portal-tv-stage", ["hm-portal-tv-stage"], [r_shell_el]))
    pa_new.extend(make_ve_pair(r_shell_el, r_shell_dt, r_stage_el, 710275002, "hm-fea-tv-shell", ["hm-fea-tv-shell"], [r_clip_el, r_bezel_el]))
    pa_new.extend(make_ve_pair(r_clip_el, r_clip_dt, r_shell_el, 710275003, "hm-fea-tv-screen-clip", ["hm-fea-tv-screen-clip"], [r_fix_remap_el, r_bug_anc_el]))

    # Fixture BindingRemapper (fixture -> team.NextFixture, type 1718188148)
    fr_el = make_ve_asset(
        r_fix_remap_el, r_clip_el, 710275004, "SI.Bindable.BindingRemapper", ["hm-fea-tv-remapper"], r_fix_remap_dt, [r_fix_sw_el]
    )
    fr_dt = copy.deepcopy(tpl_remapper)
    fr_dt["rid"] = r_fix_remap_dt
    fr_dt["data"]["uxmlAssetId"] = 710275004
    fr_dt["data"]["name"] = "hm-tv-fixture-remapper"
    fr_dt["data"]["name_UxmlAttributeFlags"] = 1
    fr_dt["data"]["Mappings"] = [{
        "m_serialisedType": 0,
        "from": "fixture",
        "to": {"m_path": "team.NextFixture"},
        "type": {"id": 1718188148},
    }]
    fr_dt["data"]["Mappings_UxmlAttributeFlags"] = 1
    pa_new.extend([fr_el, fr_dt])

    # Fixture BindableSwitchElement (0 = NoFixture standby, 1 = MatchPreviewCardHeader)
    fsw_el = make_ve_asset(
        r_fix_sw_el, r_fix_remap_el, 710275005, "SI.Bindable.BindableSwitchElement", ["hm-fea-tv-switch"], r_fix_sw_dt, [r_standby_el, r_match_el]
    )
    fsw_dt = copy.deepcopy(tpl_switch)
    fsw_dt["rid"] = r_fix_sw_dt
    fswd = fsw_dt["data"]
    fswd["uxmlAssetId"] = 710275005
    fswd["name"] = "hm-tv-fixture-switch"
    fswd["name_UxmlAttributeFlags"] = 1
    fswd["AlwaysInstantiate"] = 0
    fswd["VisibilityType"] = 0
    fswd["BindDirectAsMask"] = 0
    fswd["InvertDirectBinding"] = 0
    fswd["Binding"] = {
        "m_kind": 1,
        "m_direct": {"Path": {"m_path": "fixture"}, "Nullable": 0},
        "m_visualFunction": {
            "m_target": {"m_guid": ""},
            "m_inputs": {"m_variable": {"m_argumentBytes": []}},
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        },
    }
    fswd["Binding_UxmlAttributeFlags"] = 1
    pa_new.extend([fsw_el, fsw_dt])

    # Standby child (when no upcoming fixture / unemployed)
    pa_new.extend(make_ve_pair(r_standby_el, r_standby_dt, r_fix_sw_el, 710275006, "hm-fea-tv-standby", ["hm-fea-tv-standby"], [r_standby_lbl_el]))
    pa_new.extend(make_label_pair(r_standby_lbl_el, r_standby_lbl_dt, r_standby_el, 710275007, "FEA BROADCAST · CH 27", ["hm-fea-tv-standby-label"]))

    # Match child: Live Stadium Photo SIImage (behind) + native MatchPreviewCardHeader (foreground)
    pa_new.extend(make_ve_pair(r_match_el, r_match_dt, r_fix_sw_el, 710275008, "hm-fea-tv-match", ["hm-fea-tv-match"], [r_stad_remap_el, r_card_el]))

    # Live match-venue stadium background via DynamicReferenceToAddressableID -> graphics/pictures/team/<home_id>/kits/hmstadium
    sr_el = make_ve_asset(
        r_stad_remap_el, r_match_el, 710275014, "SI.Bindable.BindingRemapper", ["hm-fea-tv-stadium-wrap"], r_stad_remap_dt, [r_stad_img_el]
    )
    sr_dt = copy.deepcopy(tpl_remapper)
    sr_dt["rid"] = r_stad_remap_dt
    sr_dt["data"]["uxmlAssetId"] = 710275014
    sr_dt["data"]["name"] = "hm-tv-stadium-remapper"
    sr_dt["data"]["name_UxmlAttributeFlags"] = 1
    sr_dt["data"]["pickingMode"] = 1
    sr_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
    sr_dt["data"]["Mappings"] = [{
        "m_serialisedType": 0,
        "from": "hm_home",
        "to": {"m_path": "fixture.HomeTeam"},
        "type": {"id": 1145176088},
    }]
    sr_dt["data"]["Mappings_UxmlAttributeFlags"] = 1

    si_el = make_ve_asset(
        r_stad_img_el, r_stad_remap_el, 710275015, "SI.Bindable.SIImage", ["hm-fea-tv-stadium-bg"], r_stad_img_dt, []
    )
    si_dt = copy.deepcopy(tpl_siimage)
    si_dt["rid"] = r_stad_img_dt
    sid = si_dt["data"]
    sid["uxmlAssetId"] = 710275015
    sid["name"] = "hm-fea-tv-stadium-bg"
    sid["name_UxmlAttributeFlags"] = 1
    sid["pickingMode"] = 1
    sid["pickingMode_UxmlAttributeFlags"] = 1
    if "source" in sid:
        sid["source"] = {"m_FileID": 0, "m_PathID": 0}
        sid["source_UxmlAttributeFlags"] = 0
    if "scaleMode" in sid:
        sid["scaleMode"] = 1  # Unity ScaleMode.ScaleAndCrop (centered, fills TV glass cleanly)
        sid["scaleMode_UxmlAttributeFlags"] = 1
    if "ScaleMode" in sid:
        sid["ScaleMode"] = 1  # SIImage ScaleMode.ScaleAndCrop
        sid["ScaleMode_UxmlAttributeFlags"] = 1
    if "uv_UxmlAttributeFlags" in sid:
        sid["uv_UxmlAttributeFlags"] = 0
    sid["Binding"] = {
        "m_kind": 2,
        "m_direct": {"Path": {"m_path": ""}, "Nullable": 0},
        "m_visualFunction": {
            "m_target": {"m_guid": "6579775e848422d42a8a5ab277ded932"},
            "m_inputs": {
                "m_variable": {
                    "m_argumentBytes": build_dyn_kit_image_args("hm_home.KitHome", 6, "hmstadium", False)
                }
            },
            "m_outputs": {"m_variable": {"m_argumentBytes": []}},
        },
    }
    sid["Binding_UxmlAttributeFlags"] = 1
    pa_new.extend([sr_el, sr_dt, si_el, si_dt])

    card_el = copy.deepcopy(tpl_tmpl_el)
    card_el["rid"] = r_card_el
    card_el["data"]["m_Id"] = 710275009
    card_el["data"]["m_Parent"] = {"rid": r_match_el}
    card_el["data"]["m_Children"] = []
    card_el["data"]["m_RuleIndex"] = -1
    card_el["data"]["m_Classes"] = ["hm-fea-tv-card"]
    card_el["data"]["m_SerializedData"] = {"rid": r_card_dt}
    card_el["data"]["m_TemplateAlias"] = "MatchPreviewCardHeader"
    card_dt = copy.deepcopy(tpl_tmpl_data)
    card_dt["rid"] = r_card_dt
    card_dt["data"]["uxmlAssetId"] = 710275009
    card_dt["data"]["name"] = "hm-fea-tv-card"
    card_dt["data"]["name_UxmlAttributeFlags"] = 1
    card_dt["data"]["pickingMode"] = 0
    card_dt["data"]["pickingMode_UxmlAttributeFlags"] = 0
    card_dt["data"]["templateId"] = "MatchPreviewCardHeader"
    card_dt["data"]["templateId_UxmlAttributeFlags"] = 1
    pa_new.extend([card_el, card_dt])

    # Top-left Club Broadcast TV Bug overlay (hm_club -> human.club -> 22 SIStyleSetters -> .hm-tv-bug-logo)
    pa_new.extend(make_ve_pair(r_bug_anc_el, r_bug_anc_dt, r_clip_el, 710275010, "hm-tv-bug-anchor", ["hm-tv-bug-anchor"], [r_club_remap_el], ignore_picking=True))
    cr_el = make_ve_asset(
        r_club_remap_el, r_bug_anc_el, 710275011, "SI.Bindable.BindingRemapper", ["hm-tv-bug-setter"], r_club_remap_dt, [first_setter_rid]
    )
    cr_dt = copy.deepcopy(tpl_remapper)
    cr_dt["rid"] = r_club_remap_dt
    cr_dt["data"]["uxmlAssetId"] = 710275011
    cr_dt["data"]["name"] = "hm-tv-club-remapper"
    cr_dt["data"]["name_UxmlAttributeFlags"] = 1
    cr_dt["data"]["pickingMode"] = 1
    cr_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
    cr_dt["data"]["Mappings"] = [{
        "m_serialisedType": 0,
        "from": "hm_club",
        "to": {"m_path": "human.club"},
        "type": {"id": 1145176067},
    }]
    cr_dt["data"]["Mappings_UxmlAttributeFlags"] = 1
    pa_new.extend([cr_el, cr_dt])
    pa_new.extend(setter_chain)
    pa_new.extend(make_ve_pair(r_bug_logo_el, r_bug_logo_dt, setter_parent, 710275012, "hm-tv-bug-logo", ["hm-tv-bug-logo"], [], ignore_picking=True))

    # Retro CRT Bezel Frame Overlay (click-through)
    pa_new.extend(make_ve_pair(r_bezel_el, r_bezel_dt, r_shell_el, 710275013, "hm-fea-tv-bezel", ["hm-fea-tv-bezel"], [], ignore_picking=True))

    # League Fixtures widget in bottom-left LHS ([1016]), bound automatically to `comp` (synced with League Table dropdown!)
    lfix_el = copy.deepcopy(tpl_tmpl_el)
    lfix_el["rid"] = r_lfix_el
    lfix_el["data"]["m_Id"] = 710275016
    lfix_el["data"]["m_Parent"] = {"rid": 1016}
    lfix_el["data"]["m_Children"] = []
    lfix_el["data"]["m_RuleIndex"] = -1
    lfix_el["data"]["m_Classes"] = ["hm-portal-league-fixtures"]
    lfix_el["data"]["m_SerializedData"] = {"rid": r_lfix_dt}
    lfix_el["data"]["m_TemplateAlias"] = "CompetitionSiteFixturesTile_4x6"
    lfix_dt = copy.deepcopy(tpl_tmpl_data)
    lfix_dt["rid"] = r_lfix_dt
    lfix_dt["data"]["uxmlAssetId"] = 710275016
    lfix_dt["data"]["name"] = "hm-portal-league-fixtures"
    lfix_dt["data"]["name_UxmlAttributeFlags"] = 1
    lfix_dt["data"]["pickingMode"] = 0
    lfix_dt["data"]["pickingMode_UxmlAttributeFlags"] = 0
    lfix_dt["data"]["templateId"] = "CompetitionSiteFixturesTile_4x6"
    lfix_dt["data"]["templateId_UxmlAttributeFlags"] = 1
    pa_new.extend([lfix_el, lfix_dt])
    pa_by_rid[1016]["data"]["m_Children"] = [{"rid": r_lfix_el}]

    # Insert FEA TV Stage at index 0 of [1008] (above [1014] bottom row)
    pa_by_rid[1008]["data"]["m_Children"].insert(0, {"rid": r_stage_el})
    pa_refs.extend(pa_new)
    objs[PID_PORTAL_ADAPTIVE].save_typetree(t_pa)

    # =========================================================================
    # VTAs 5, 6, 7: Clean-Room Tactics Pitch Player Card
    #   - TacticsPositionCombined  (pid=3127595210179668386) -> Combined view
    #   - TacticsPositionDetailed  (pid=-8273082868742719783) -> IP/OOP/Dual hero
    #   - PositionIndicatorDetails (pid=1476694543497088899) -> IP/OOP/Dual details
    #
    # Original Hollyman 2.0 layout (zero third-party copying):
    #   1) Player Face Portrait (PersonPicture) + miniature corner Nation Flag
    #      to the left of the kit (hidden automatically on empty slots).
    #   2) Real 2D Match-Adaptive Kit (Team.KitHome / Team.KitAway via
    #      Team.NextMatchLocation + Team.KitHomeGK for GK) overlaid inside
    #      FMTacticsShirt with crisp squad number (ghostsquadnumber).
    #   3) Horizontal Linear Condition Bar (SIProgressBar, 0..100, color-graded
    #      Red->Orange->Yellow->Green) directly UNDER the 5 stars.
    #   4) Prominent Left & Right Foot Power Boots centered directly UNDER
    #      the player name.
    # =========================================================================
    foot_refs = {r["rid"]: r for r in donor_trees[PID_DONOR_FOOT]["references"]["RefIds"]}
    tpl_left_foot_dt = copy.deepcopy(foot_refs[foot_refs[1011]["data"]["m_SerializedData"]["rid"]])
    tpl_right_foot_dt = copy.deepcopy(foot_refs[foot_refs[1012]["data"]["m_SerializedData"]["rid"]])

    bar_refs = {r["rid"]: r for r in donor_trees[PID_DONOR_SUIT_BAR]["references"]["RefIds"]}
    tpl_progbar_dt = copy.deepcopy(bar_refs[bar_refs[1002]["data"]["m_SerializedData"]["rid"]])

    upc_refs = {r["rid"]: r for r in donor_trees[PID_DONOR_UPCOMING]["references"]["RefIds"]}
    tpl_sivis_home_dt = copy.deepcopy(upc_refs[upc_refs[1077]["data"]["m_SerializedData"]["rid"]])
    tpl_sivis_away_dt = copy.deepcopy(upc_refs[upc_refs[1078]["data"]["m_SerializedData"]["rid"]])
    tpl_kit_home_dt = copy.deepcopy(upc_refs[upc_refs[1113]["data"]["m_SerializedData"]["rid"]])
    tpl_kit_away_dt = copy.deepcopy(upc_refs[upc_refs[1115]["data"]["m_SerializedData"]["rid"]])

    flg_refs = {r["rid"]: r for r in donor_trees[PID_DONOR_FILLED_LG]["references"]["RefIds"]}
    tpl_kit_gk_dt = copy.deepcopy(flg_refs[1027])

    # Clean SIVisible template from TacticsPositionCombined [1031]
    tpc_refs_init = {r["rid"]: r for r in trees[PID_TACTICS_POS_COMBINED]["references"]["RefIds"]}
    tpl_sivis_direct = copy.deepcopy(tpc_refs_init[tpc_refs_init[1031]["data"]["m_SerializedData"]["rid"]])

    def make_sivis_direct(el_rid: int, dt_rid: int, parent_rid: int, eid: int, name: str, classes: list[str], children: list[int], path: str, ignore_picking: bool = True):
        el = make_ve_asset(el_rid, parent_rid, eid, "SI.Bindable.SIVisible", classes, dt_rid, children)
        dt = copy.deepcopy(tpl_sivis_direct)
        dt["rid"] = dt_rid
        d = dt["data"]
        d["uxmlAssetId"] = eid
        d["name"] = name
        d["name_UxmlAttributeFlags"] = 1
        d["pickingMode"] = 1 if ignore_picking else 0
        d["pickingMode_UxmlAttributeFlags"] = 1 if ignore_picking else 0
        d["InvertDirectBinding"] = 0
        d["InvertDirectBinding_UxmlAttributeFlags"] = 0
        d["Binding"] = {
            "m_kind": 1,
            "m_direct": {"Path": {"m_path": path}, "Nullable": 0},
            "m_visualFunction": {
                "m_target": {"m_guid": ""},
                "m_inputs": {"m_variable": {"m_argumentBytes": []}},
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            },
        }
        d["Binding_UxmlAttributeFlags"] = 1
        return [el, dt]

    def add_tactics_card_enhancements(
        tt: dict,
        draggable_rid: int,
        row_rid: int,
        ip_role_rid: int,
        shirt_rid: int,
        oop_role_rid: int,
        id_base: int,
    ) -> None:
        """
        Clean-room Tactics Pitch Player Card:
          - Stacked IP (top) + OOP (bottom) Role Movement Icons to the LEFT of Player Face
          - Clean 34x34 Player Face (no flag) + Live Match-Adaptive Real 2D Kit & crisp Number
          - Colored Green/Yellow/Red L+R Boots:
              * Outfield players: centered directly UNDER the card (never overlaps Player Name!)
              * Goalkeeper only: cleanly to the LEFT of GK's face (so it never clips off pitch bottom!)
          - Full-size vanilla 5 Stars (no battery bar)
        """
        if not any(u.get("alias") == "PersonPicture" for u in tt["m_Usings"]):
            tt["m_Usings"].append({
                "alias": "PersonPicture",
                "path": "a3126e03e5bea6348ba86f23b5c5d7de",
                "asset": {"m_FileID": 0, "m_PathID": 0},
            })

        refs = tt["references"]["RefIds"]
        by_rid = {r["rid"]: r for r in refs}
        next_rid = max(r["rid"] for r in refs) + 20
        added: list[dict] = []

        def alloc2() -> tuple[int, int]:
            nonlocal next_rid
            a, b = next_rid, next_rid + 1
            next_rid += 2
            return a, b

        def make_boots_pair(parent_rid: int, eid_start: int, wrap_cls: str) -> int:
            """Create BindingRemapper(Player -> position.Player) with Green/Yellow/Red L+R boot SIStyleSetters."""
            r_brem_el, r_brem_dt = alloc2()
            r_lset_el, r_lset_dt = alloc2()
            r_lico_el, r_lico_dt = alloc2()
            r_rset_el, r_rset_dt = alloc2()
            r_rico_el, r_rico_dt = alloc2()

            brem_el = make_ve_asset(
                r_brem_el, parent_rid, eid_start, "SI.Bindable.BindingRemapper",
                [wrap_cls], r_brem_dt, [r_lset_el, r_rset_el],
            )
            brem_dt = copy.deepcopy(tpl_remapper)
            brem_dt["rid"] = r_brem_dt
            brem_dt["data"]["uxmlAssetId"] = eid_start
            brem_dt["data"]["name"] = wrap_cls
            brem_dt["data"]["name_UxmlAttributeFlags"] = 1
            brem_dt["data"]["pickingMode"] = 1
            brem_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
            brem_dt["data"]["Mappings"] = [{
                "m_serialisedType": 0,
                "from": "Player",
                "to": {"m_path": "position.Player"},
                "type": {"id": 1145176065},
            }]
            brem_dt["data"]["Mappings_UxmlAttributeFlags"] = 1

            lset_el = make_ve_asset(
                r_lset_el, r_brem_el, eid_start + 1, "SI.Bindable.SIStyleSetter",
                ["hm-pitch-boot-slot"], r_lset_dt, [r_lico_el],
            )
            lset_dt = copy.deepcopy(tpl_stylesetter)
            lset_dt["rid"] = r_lset_dt
            lset_dt["data"]["uxmlAssetId"] = eid_start + 1
            lset_dt["data"]["name"] = "hm-pitch-left-boot-setter"
            lset_dt["data"]["name_UxmlAttributeFlags"] = 1
            lset_dt["data"]["pickingMode"] = 1
            lset_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
            lset_dt["data"]["BindFunction"] = {
                "m_target": {"m_guid": "e930251618f03ce409af91c288df22bb"},
                "m_inputs": {
                    "m_variable": {
                        "m_argumentBytes": build_int_range_style_args(
                            "Player.Footedness.LeftFootedness",
                            "106526b643a418c4c8e20bbdcd5ca56d",
                            "XXLLeftImage",
                        )
                    }
                },
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            }
            lset_dt["data"]["BindFunction_UxmlAttributeFlags"] = 1
            added.extend(
                make_ve_pair(
                    r_lico_el, r_lico_dt, r_lset_el, eid_start + 2, "hm-boot-left",
                    ["hm-boot-icon", "hm-boot-left"], [], ignore_picking=True,
                )
            )

            rset_el = make_ve_asset(
                r_rset_el, r_brem_el, eid_start + 3, "SI.Bindable.SIStyleSetter",
                ["hm-pitch-boot-slot"], r_rset_dt, [r_rico_el],
            )
            rset_dt = copy.deepcopy(tpl_stylesetter)
            rset_dt["rid"] = r_rset_dt
            rset_dt["data"]["uxmlAssetId"] = eid_start + 3
            rset_dt["data"]["name"] = "hm-pitch-right-boot-setter"
            rset_dt["data"]["name_UxmlAttributeFlags"] = 1
            rset_dt["data"]["pickingMode"] = 1
            rset_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
            rset_dt["data"]["BindFunction"] = {
                "m_target": {"m_guid": "e930251618f03ce409af91c288df22bb"},
                "m_inputs": {
                    "m_variable": {
                        "m_argumentBytes": build_int_range_style_args(
                            "Player.Footedness.RightFootedness",
                            "106526b643a418c4c8e20bbdcd5ca56d",
                            "XXLRightImage",
                        )
                    }
                },
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            }
            rset_dt["data"]["BindFunction_UxmlAttributeFlags"] = 1
            added.extend(
                make_ve_pair(
                    r_rico_el, r_rico_dt, r_rset_el, eid_start + 4, "hm-boot-right",
                    ["hm-boot-icon", "hm-boot-right"], [], ignore_picking=True,
                )
            )
            added.extend([brem_el, brem_dt, lset_el, lset_dt, rset_el, rset_dt])
            return r_brem_el

        def make_gk_switch(parent_rid: int, eid: int, name: str, cls: str, child0: int, child1: int) -> int:
            r_sw_el, r_sw_dt = alloc2()
            sw_el = make_ve_asset(
                r_sw_el, parent_rid, eid, "SI.Bindable.BindableSwitchElement",
                [cls], r_sw_dt, [child0, child1],
            )
            sw_dt = copy.deepcopy(tpl_switch)
            sw_dt["rid"] = r_sw_dt
            swd = sw_dt["data"]
            swd["uxmlAssetId"] = eid
            swd["name"] = name
            swd["name_UxmlAttributeFlags"] = 1
            swd["pickingMode"] = 1
            swd["pickingMode_UxmlAttributeFlags"] = 1
            swd["AlwaysInstantiate"] = 0
            swd["VisibilityType"] = 0
            swd["BindDirectAsMask"] = 0
            swd["InvertDirectBinding"] = 0
            swd["Binding"] = {
                "m_kind": 1,
                "m_direct": {"Path": {"m_path": "tactic.UseGoalkeeperShirt"}, "Nullable": 0},
                "m_visualFunction": {
                    "m_target": {"m_guid": ""},
                    "m_inputs": {"m_variable": {"m_argumentBytes": []}},
                    "m_outputs": {"m_variable": {"m_argumentBytes": []}},
                },
            }
            swd["Binding_UxmlAttributeFlags"] = 1
            added.extend([sw_el, sw_dt])
            return r_sw_el

        # --- A. Stack IP (top) & OOP (bottom) Role Movement Icons cleanly to the LEFT of Face ---
        r_rcol_el, r_rcol_dt = alloc2()
        row_kids = by_rid[row_rid]["data"]["m_Children"]
        row_kids[:] = [c for c in row_kids if c["rid"] not in (ip_role_rid, oop_role_rid)]
        by_rid[ip_role_rid]["data"]["m_Parent"] = {"rid": r_rcol_el}
        by_rid[oop_role_rid]["data"]["m_Parent"] = {"rid": r_rcol_el}
        if "hm-pitch-role-item" not in by_rid[ip_role_rid]["data"]["m_Classes"]:
            by_rid[ip_role_rid]["data"]["m_Classes"].append("hm-pitch-role-item")
        if "hm-pitch-role-item" not in by_rid[oop_role_rid]["data"]["m_Classes"]:
            by_rid[oop_role_rid]["data"]["m_Classes"].append("hm-pitch-role-item")
        added.extend(
            make_ve_pair(
                r_rcol_el, r_rcol_dt, row_rid, id_base + 50, "hm-pitch-role-icons-col",
                ["hm-pitch-role-icons-col"], [ip_role_rid, oop_role_rid], ignore_picking=True,
            )
        )

        # --- B. GK-only left boots + Clean Player Face Portrait (NO flag!) left of 2D Kit ---
        r_fvis_el, r_fvis_dt = alloc2()
        r_gk_empty_el, r_gk_empty_dt = alloc2()
        r_frem_el, r_frem_dt = alloc2()
        r_face_el, r_face_dt = alloc2()

        # Allocate switch container RIDs by building children first
        r_gksw_el, r_gksw_dt = alloc2()
        r_gk_boots_el = make_boots_pair(r_gksw_el, id_base + 2, "hm-pitch-boots-gk")
        added.extend(
            make_ve_pair(
                r_gk_empty_el, r_gk_empty_dt, r_gksw_el, id_base + 7, "hm-pitch-empty",
                ["hm-pitch-empty"], [], ignore_picking=True,
            )
        )
        gksw_el = make_ve_asset(
            r_gksw_el, r_fvis_el, id_base + 8, "SI.Bindable.BindableSwitchElement",
            ["hm-pitch-gk-boots-switch"], r_gksw_dt, [r_gk_empty_el, r_gk_boots_el],
        )
        gksw_dt = copy.deepcopy(tpl_switch)
        gksw_dt["rid"] = r_gksw_dt
        gkswd = gksw_dt["data"]
        gkswd["uxmlAssetId"] = id_base + 8
        gkswd["name"] = "hm-pitch-gk-boots-switch"
        gkswd["name_UxmlAttributeFlags"] = 1
        gkswd["pickingMode"] = 1
        gkswd["pickingMode_UxmlAttributeFlags"] = 1
        gkswd["AlwaysInstantiate"] = 0
        gkswd["VisibilityType"] = 0
        gkswd["BindDirectAsMask"] = 0
        gkswd["InvertDirectBinding"] = 0
        gkswd["Binding"] = {
            "m_kind": 1,
            "m_direct": {"Path": {"m_path": "tactic.UseGoalkeeperShirt"}, "Nullable": 0},
            "m_visualFunction": {
                "m_target": {"m_guid": ""},
                "m_inputs": {"m_variable": {"m_argumentBytes": []}},
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            },
        }
        gkswd["Binding_UxmlAttributeFlags"] = 1
        added.extend([gksw_el, gksw_dt])

        added.extend(
            make_sivis_direct(
                r_fvis_el, r_fvis_dt, row_rid, id_base + 1, "hm-pitch-hero-left",
                ["hm-pitch-hero-left"], [r_gksw_el, r_frem_el], "position.Player", ignore_picking=True,
            )
        )

        # Clean Player Face Portrait (no nationality flag)
        frem_el = make_ve_asset(
            r_frem_el, r_fvis_el, id_base + 9, "SI.Bindable.BindingRemapper",
            ["hm-pitch-face-remap"], r_frem_dt, [r_face_el],
        )
        frem_dt = copy.deepcopy(tpl_remapper)
        frem_dt["rid"] = r_frem_dt
        frem_dt["data"]["uxmlAssetId"] = id_base + 9
        frem_dt["data"]["name"] = "hm-pitch-face-remap"
        frem_dt["data"]["name_UxmlAttributeFlags"] = 1
        frem_dt["data"]["pickingMode"] = 1
        frem_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
        frem_dt["data"]["Mappings"] = [{
            "m_serialisedType": 0,
            "from": "person",
            "to": {"m_path": "position.Player"},
            "type": {"id": 1145176065},
        }]
        frem_dt["data"]["Mappings_UxmlAttributeFlags"] = 1

        face_el = copy.deepcopy(tpl_tmpl_el)
        face_el["rid"] = r_face_el
        face_el["data"]["m_Id"] = id_base + 60
        face_el["data"]["m_Parent"] = {"rid": r_frem_el}
        face_el["data"]["m_Children"] = []
        face_el["data"]["m_RuleIndex"] = -1
        face_el["data"]["m_Classes"] = ["hm-pitch-face-portrait"]
        face_el["data"]["m_SerializedData"] = {"rid": r_face_dt}
        face_el["data"]["m_TemplateAlias"] = "PersonPicture"
        face_dt = copy.deepcopy(tpl_tmpl_data)
        face_dt["rid"] = r_face_dt
        face_dt["data"]["uxmlAssetId"] = id_base + 60
        face_dt["data"]["name"] = "hm-pitch-face-portrait"
        face_dt["data"]["name_UxmlAttributeFlags"] = 1
        face_dt["data"]["pickingMode"] = 1
        face_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
        face_dt["data"]["templateId"] = "PersonPicture"
        face_dt["data"]["templateId_UxmlAttributeFlags"] = 1
        added.extend([frem_el, frem_dt, face_el, face_dt])

        # Insert [GK Boots + Borderless Face] right before FMTacticsShirt,
        # and [Stacked IP (top) / OOP (bottom) Role Movement Icons] right AFTER FMTacticsShirt
        s_idx = next(i for i, c in enumerate(row_kids) if c["rid"] == shirt_rid)
        row_kids.insert(s_idx, {"rid": r_fvis_el})
        row_kids.insert(s_idx + 2, {"rid": r_rcol_el})

        # --- C. Outfield-ONLY Colored L/R Boots floating cleanly directly UNDER the card ---
        r_bvis_el, r_bvis_dt = alloc2()
        r_bsw_el, r_bsw_dt = alloc2()
        r_out_empty_el, r_out_empty_dt = alloc2()
        r_out_boots_el = make_boots_pair(r_bsw_el, id_base + 70, "hm-pitch-boots-pill")
        added.extend(
            make_ve_pair(
                r_out_empty_el, r_out_empty_dt, r_bsw_el, id_base + 76, "hm-pitch-empty",
                ["hm-pitch-empty"], [], ignore_picking=True,
            )
        )
        bsw_el = make_ve_asset(
            r_bsw_el, r_bvis_el, id_base + 77, "SI.Bindable.BindableSwitchElement",
            ["hm-pitch-bottom-boots-switch"], r_bsw_dt, [r_out_boots_el, r_out_empty_el],
        )
        bsw_dt = copy.deepcopy(tpl_switch)
        bsw_dt["rid"] = r_bsw_dt
        bswd = bsw_dt["data"]
        bswd["uxmlAssetId"] = id_base + 77
        bswd["name"] = "hm-pitch-bottom-boots-switch"
        bswd["name_UxmlAttributeFlags"] = 1
        bswd["pickingMode"] = 1
        bswd["pickingMode_UxmlAttributeFlags"] = 1
        bswd["AlwaysInstantiate"] = 0
        bswd["VisibilityType"] = 0
        bswd["BindDirectAsMask"] = 0
        bswd["InvertDirectBinding"] = 0
        bswd["Binding"] = {
            "m_kind": 1,
            "m_direct": {"Path": {"m_path": "tactic.UseGoalkeeperShirt"}, "Nullable": 0},
            "m_visualFunction": {
                "m_target": {"m_guid": ""},
                "m_inputs": {"m_variable": {"m_argumentBytes": []}},
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            },
        }
        bswd["Binding_UxmlAttributeFlags"] = 1
        added.extend([bsw_el, bsw_dt])
        added.extend(
            make_sivis_direct(
                r_bvis_el, r_bvis_dt, draggable_rid, id_base + 78, "hm-pitch-boots-bottom",
                ["hm-pitch-boots-bottom"], [r_bsw_el], "position.Player", ignore_picking=True,
            )
        )
        if "hm-pitch-card-host" not in by_rid[draggable_rid]["data"]["m_Classes"]:
            by_rid[draggable_rid]["data"]["m_Classes"].append("hm-pitch-card-host")
        by_rid[draggable_rid]["data"]["m_Children"].append({"rid": r_bvis_el})

        # --- B. Match-Adaptive Real 2D Kit Overlay inside FMTacticsShirt ---
        r_kwrap_el, r_kwrap_dt = alloc2()
        r_ksw_el, r_ksw_dt = alloc2()
        r_kout_el, r_kout_dt = alloc2()
        r_vh_el, r_vh_dt = alloc2()
        r_ih_el, r_ih_dt = alloc2()
        r_va_el, r_va_dt = alloc2()
        r_ia_el, r_ia_dt = alloc2()
        r_igk_el, r_igk_dt = alloc2()
        r_num_el, r_num_dt = alloc2()

        added.extend(
            make_ve_pair(
                r_kwrap_el, r_kwrap_dt, shirt_rid, id_base + 10, "hm-pitch-kit-wrap",
                ["hm-pitch-kit-wrap"], [r_ksw_el, r_num_el], ignore_picking=True,
            )
        )
        ksw_el = make_ve_asset(
            r_ksw_el, r_kwrap_el, id_base + 11, "SI.Bindable.BindableSwitchElement",
            ["hm-pitch-kit-switch"], r_ksw_dt, [r_kout_el, r_igk_el],
        )
        ksw_dt = copy.deepcopy(tpl_switch)
        ksw_dt["rid"] = r_ksw_dt
        kswd = ksw_dt["data"]
        kswd["uxmlAssetId"] = id_base + 11
        kswd["name"] = "hm-pitch-kit-switch"
        kswd["name_UxmlAttributeFlags"] = 1
        kswd["pickingMode"] = 1
        kswd["pickingMode_UxmlAttributeFlags"] = 1
        kswd["AlwaysInstantiate"] = 0
        kswd["VisibilityType"] = 0
        kswd["BindDirectAsMask"] = 0
        kswd["InvertDirectBinding"] = 0
        kswd["Binding"] = {
            "m_kind": 1,
            "m_direct": {"Path": {"m_path": "tactic.UseGoalkeeperShirt"}, "Nullable": 0},
            "m_visualFunction": {
                "m_target": {"m_guid": ""},
                "m_inputs": {"m_variable": {"m_argumentBytes": []}},
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            },
        }
        kswd["Binding_UxmlAttributeFlags"] = 1
        added.extend([ksw_el, ksw_dt])

        # Outfield Home / Away switch via Team.NextMatchLocation (!=2 Home, ==2 Away)
        added.extend(
            make_ve_pair(
                r_kout_el, r_kout_dt, r_ksw_el, id_base + 12, "hm-pitch-kit-outfield",
                ["hm-pitch-kit-outfield"], [r_vh_el, r_va_el], ignore_picking=True,
            )
        )

        vh_el = make_ve_asset(r_vh_el, r_kout_el, id_base + 13, "SI.Bindable.SIVisible", ["hm-pitch-kit-slot"], r_vh_dt, [r_ih_el])
        vh_dt = copy.deepcopy(tpl_sivis_home_dt)
        vh_dt["rid"] = r_vh_dt
        vh_dt["data"]["uxmlAssetId"] = id_base + 13
        vh_dt["data"]["name"] = "hm-pitch-kit-home-vis"
        vh_dt["data"]["name_UxmlAttributeFlags"] = 1
        vh_dt["data"]["pickingMode"] = 1
        vh_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1

        ih_el = make_ve_asset(r_ih_el, r_vh_el, id_base + 14, "SI.Bindable.SIImage", ["hm-pitch-kit-2d"], r_ih_dt, [])
        ih_dt = copy.deepcopy(tpl_kit_home_dt)
        ih_dt["rid"] = r_ih_dt
        ih_dt["data"]["uxmlAssetId"] = id_base + 14
        ih_dt["data"]["name"] = "hm-pitch-kit-home-img"
        ih_dt["data"]["name_UxmlAttributeFlags"] = 1
        ih_dt["data"]["pickingMode"] = 1
        ih_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1

        va_el = make_ve_asset(r_va_el, r_kout_el, id_base + 15, "SI.Bindable.SIVisible", ["hm-pitch-kit-slot"], r_va_dt, [r_ia_el])
        va_dt = copy.deepcopy(tpl_sivis_away_dt)
        va_dt["rid"] = r_va_dt
        va_dt["data"]["uxmlAssetId"] = id_base + 15
        va_dt["data"]["name"] = "hm-pitch-kit-away-vis"
        va_dt["data"]["name_UxmlAttributeFlags"] = 1
        va_dt["data"]["pickingMode"] = 1
        va_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1

        ia_el = make_ve_asset(r_ia_el, r_va_el, id_base + 16, "SI.Bindable.SIImage", ["hm-pitch-kit-2d"], r_ia_dt, [])
        ia_dt = copy.deepcopy(tpl_kit_away_dt)
        ia_dt["rid"] = r_ia_dt
        ia_dt["data"]["uxmlAssetId"] = id_base + 16
        ia_dt["data"]["name"] = "hm-pitch-kit-away-img"
        ia_dt["data"]["name_UxmlAttributeFlags"] = 1
        ia_dt["data"]["pickingMode"] = 1
        ia_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1

        # GK 2D kit (RT=8 Kit2DGK)
        igk_el = make_ve_asset(r_igk_el, r_ksw_el, id_base + 17, "SI.Bindable.SIImage", ["hm-pitch-kit-2d"], r_igk_dt, [])
        igk_dt = copy.deepcopy(tpl_kit_gk_dt)
        igk_dt["rid"] = r_igk_dt
        igk_dt["data"]["uxmlAssetId"] = id_base + 17
        igk_dt["data"]["name"] = "hm-pitch-kit-gk-img"
        igk_dt["data"]["name_UxmlAttributeFlags"] = 1
        igk_dt["data"]["pickingMode"] = 1
        igk_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1

        # Bold shirt number overlay bound to ghostsquadnumber
        num_el = make_ve_asset(r_num_el, r_kwrap_el, id_base + 18, "SI.Bindable.SIText", ["hm-pitch-kit-num"], r_num_dt, [])
        num_dt = copy.deepcopy(tpl_sitext)
        num_dt["rid"] = r_num_dt
        nd = num_dt["data"]
        nd["uxmlAssetId"] = id_base + 18
        nd["name"] = "hm-pitch-kit-num"
        nd["name_UxmlAttributeFlags"] = 1
        nd["pickingMode"] = 1
        nd["pickingMode_UxmlAttributeFlags"] = 1
        nd["text"] = ""
        nd["text_UxmlAttributeFlags"] = 0
        nd["TextBinding"] = {
            "m_kind": 1,
            "m_direct": {"Path": {"m_path": "ghostsquadnumber"}, "Nullable": 0},
            "m_visualFunction": {
                "m_target": {"m_guid": ""},
                "m_inputs": {"m_variable": {"m_argumentBytes": []}},
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            },
        }
        nd["TextBinding_UxmlAttributeFlags"] = 1

        added.extend([vh_el, vh_dt, ih_el, ih_dt, va_el, va_dt, ia_el, ia_dt, igk_el, igk_dt, num_el, num_dt])

        # Insert kit overlay at index 0 of FMTacticsShirt (behind click button) and tag FMTacticsShirt
        if "hm-pitch-shirt-host" not in by_rid[shirt_rid]["data"]["m_Classes"]:
            by_rid[shirt_rid]["data"]["m_Classes"].append("hm-pitch-shirt-host")
        by_rid[shirt_rid]["data"]["m_Children"].insert(0, {"rid": r_kwrap_el})
        refs.extend(added)

    # Apply to VTA 5: TacticsPositionCombined (Combined view)
    add_tactics_card_enhancements(
        trees[PID_TACTICS_POS_COMBINED],
        draggable_rid=1016,
        row_rid=1021,
        ip_role_rid=1029,
        shirt_rid=1030,
        oop_role_rid=1033,
        id_base=710278000,
    )
    objs[PID_TACTICS_POS_COMBINED].save_typetree(trees[PID_TACTICS_POS_COMBINED])

    # Apply to VTA 6: TacticsPositionDetailed (IP / OOP / Dual views — PositionIndicatorDetails stays 100% vanilla!)
    add_tactics_card_enhancements(
        trees[PID_TACTICS_POS_DETAILED],
        draggable_rid=1010,
        row_rid=1018,
        ip_role_rid=1024,
        shirt_rid=1025,
        oop_role_rid=1028,
        id_base=710278200,
    )
    objs[PID_TACTICS_POS_DETAILED].save_typetree(trees[PID_TACTICS_POS_DETAILED])

    # =========================================================================
    # 4. Save gameworld bundle in memory, reload via UnityPy & build deltas
    # =========================================================================
    patched_bundle_bytes = env.file.save(packer="lz4")
    verify_env = UnityPy.load(patched_bundle_bytes)
    target_meta = [
        (PID_SECNAV, "SecondaryNavigationBar"),
        (PID_PITCH_SINGLE, "TacticalPlannerCollapsablePitchesSingle"),
        (PID_PITCH_HEADER, "TacticalPlannerTeamShapePitchHeader"),
        (PID_PORTAL_ADAPTIVE, "PortalAdaptiveContentBlock"),
        (PID_TACTICS_POS_COMBINED, "TacticsPositionCombined"),
        (PID_TACTICS_POS_DETAILED, "TacticsPositionDetailed"),
    ]
    gameworld_patches = []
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
        assert patched_raw != orig_raw, f"{expected_name} did not change"
        ops = make_delta(orig_raw, patched_raw)
        assert apply_delta(orig_raw, ops) == patched_raw, f"Delta verification failed for {expected_name}"
        ins = sum(len(base64.b64decode(o["data"])) for o in ops if o["op"] == "insert")
        total_inserted += ins
        orig_sha = hashlib.sha256(orig_raw).hexdigest()
        patched_sha = hashlib.sha256(patched_raw).hexdigest()
        print(f"[OK] {expected_name}: {len(orig_raw)} -> {len(patched_raw)} bytes (+{ins} inserted bytes, {len(ops)} ops)")
        gameworld_patches.append({
            "assetName": expected_name,
            "pathId": pid,
            "originalSha256": orig_sha,
            "patchedSha256": patched_sha,
            "originalSize": len(orig_raw),
            "patchedSize": len(patched_raw),
            "ops": ops,
        })

    # =========================================================================
    # 5. Bundle 2: ui-tileslayouts_assets_all.bundle — Portal-Medium & Portal-Small
    #    Keeps Messages on the left (as requested!) + Right Column intact,
    #    replaces FixtureSchedule on Medium/Small with TransferBudget & WageBudget.
    #    Portal-Large (Messages 0..6, PortalAdaptiveContent 6..16, Right Col 16..20)
    #    stays clean with Messages on the left!
    # =========================================================================
    if not VANILLA_TILES_BUNDLE.is_file():
        raise SystemExit(f"Vanilla FM27 tiles bundle not found: {VANILLA_TILES_BUNDLE}")

    env_tiles = UnityPy.load(str(VANILLA_TILES_BUNDLE))
    tile_pids = (
        PID_PORTAL_LARGE,
        PID_PORTAL_MEDIUM,
        PID_PORTAL_SMALL,
        PID_CAL_FIX_LARGE,
        PID_CAL_FIX_STANDARD,
        PID_CAL_FIX_SMALL,
    )
    t_objs = {}
    t_orig_raws = {}
    t_trees = {}
    for obj in env_tiles.objects:
        if obj.type.name == "MonoBehaviour" and obj.path_id in tile_pids:
            t_objs[obj.path_id] = obj
            t_orig_raws[obj.path_id] = bytes(obj.get_raw_data())
            t_trees[obj.path_id] = obj.read_typetree()
    assert len(t_objs) == len(tile_pids), f"Missing tile compositions: found {list(t_objs.keys())}"

    pl_comps = t_trees[PID_PORTAL_LARGE]["m_gridComponents"]
    tpl_transfer = copy.deepcopy(next(c for c in pl_comps if c["m_elementID"] == "TransferBudget"))
    tpl_wage = copy.deepcopy(next(c for c in pl_comps if c["m_elementID"] == "WageBudget"))

    # Portal-Medium (16x8): keep Messages (0,0,4x8) & PortalAdaptiveContent (4,0,8x8),
    # replace FixtureSchedule (12,4,4x4) with TransferBudget (12,4,4x2) + WageBudget (12,6,4x2)
    new_pm = [c for c in t_trees[PID_PORTAL_MEDIUM]["m_gridComponents"] if c["m_elementID"] != "FixtureSchedule"]
    tb_med = copy.deepcopy(tpl_transfer)
    tb_med["m_location"] = {"x": 12, "y": 4, "width": 4, "height": 2}
    tb_med["m_features"] = 0
    wb_med = copy.deepcopy(tpl_wage)
    wb_med["m_location"] = {"x": 12, "y": 6, "width": 4, "height": 2}
    wb_med["m_features"] = 0
    new_pm.extend([tb_med, wb_med])
    t_trees[PID_PORTAL_MEDIUM]["m_gridComponents"] = new_pm
    t_objs[PID_PORTAL_MEDIUM].save_typetree(t_trees[PID_PORTAL_MEDIUM])

    # Portal-Small (12x8): keep Messages (0,0,4x8) & PortalAdaptiveContent (4,0,4x8),
    # replace FixtureSchedule (8,4,4x4) with TransferBudget (8,4,4x2) + WageBudget (8,6,4x2)
    new_ps = [c for c in t_trees[PID_PORTAL_SMALL]["m_gridComponents"] if c["m_elementID"] != "FixtureSchedule"]
    tb_sm = copy.deepcopy(tpl_transfer)
    tb_sm["m_location"] = {"x": 8, "y": 4, "width": 4, "height": 2}
    tb_sm["m_features"] = 0
    wb_sm = copy.deepcopy(tpl_wage)
    wb_sm["m_location"] = {"x": 8, "y": 6, "width": 4, "height": 2}
    wb_sm["m_features"] = 0
    new_ps.extend([tb_sm, wb_sm])
    t_trees[PID_PORTAL_SMALL]["m_gridComponents"] = new_ps
    t_objs[PID_PORTAL_SMALL].save_typetree(t_trees[PID_PORTAL_SMALL])

    # Calendar -> Fixtures Left/Right Swap (Large 20x9, Standard 16x7, Small 12x7):
    # Move Selected Match / Compact Square FEA TV column to LEFT, Fixtures table to RIGHT.
    cal_swaps = {
        PID_CAL_FIX_LARGE: {
            "FixtureTeamBody": {"x": 0, "y": 0, "width": 6, "height": 7},
            "PreviousMeetings": {"x": 0, "y": 7, "width": 4, "height": 2},
            "MatchReport": {"x": 4, "y": 7, "width": 2, "height": 2},
            "CalendarFixtures": {"x": 6, "y": 0, "width": 14, "height": 9},
        },
        PID_CAL_FIX_STANDARD: {
            "FixtureTeamBody": {"x": 0, "y": 0, "width": 4, "height": 5},
            "PreviousMeetings": {"x": 0, "y": 5, "width": 2, "height": 2},
            "MatchReport": {"x": 2, "y": 5, "width": 2, "height": 2},
            "CalendarFixtures": {"x": 4, "y": 0, "width": 12, "height": 7},
        },
        PID_CAL_FIX_SMALL: {
            "FixtureTeamBody": {"x": 0, "y": 0, "width": 4, "height": 5},
            "PreviousMeetings": {"x": 0, "y": 5, "width": 2, "height": 2},
            "MatchReport": {"x": 2, "y": 5, "width": 2, "height": 2},
            "CalendarFixtures": {"x": 4, "y": 0, "width": 8, "height": 7},
        },
    }
    for pid, locs in cal_swaps.items():
        for comp in t_trees[pid]["m_gridComponents"]:
            eid = comp["m_elementID"]
            if eid in locs:
                comp["m_location"] = locs[eid]
        t_objs[pid].save_typetree(t_trees[pid])

    patched_tiles_bytes = env_tiles.file.save(packer="lz4")
    verify_tiles = UnityPy.load(patched_tiles_bytes)
    tiles_meta = [
        (PID_PORTAL_MEDIUM, "Portal-Medium"),
        (PID_PORTAL_SMALL, "Portal-Small"),
        (PID_CAL_FIX_LARGE, "CalendarToolFixturesGridComposition-Large"),
        (PID_CAL_FIX_STANDARD, "CalendarToolFixturesGridComposition-Standard"),
        (PID_CAL_FIX_SMALL, "CalendarToolFixturesGridComposition-Small"),
    ]
    tiles_patches = []
    for pid, expected_name in tiles_meta:
        found = next((o for o in verify_tiles.objects if o.type.name == "MonoBehaviour" and o.path_id == pid), None)
        assert found is not None, f"Reload missing {expected_name}"
        vt = found.read_typetree()
        assert vt["m_Name"] == expected_name
        patched_raw = bytes(found.get_raw_data())
        orig_raw = t_orig_raws[pid]
        assert patched_raw != orig_raw, f"{expected_name} did not change"
        ops = make_delta(orig_raw, patched_raw)
        assert apply_delta(orig_raw, ops) == patched_raw, f"Delta verification failed for {expected_name}"
        ins = sum(len(base64.b64decode(o["data"])) for o in ops if o["op"] == "insert")
        total_inserted += ins
        orig_sha = hashlib.sha256(orig_raw).hexdigest()
        patched_sha = hashlib.sha256(patched_raw).hexdigest()
        print(f"[OK] {expected_name}: {len(orig_raw)} -> {len(patched_raw)} bytes (+{ins} inserted bytes, {len(ops)} ops)")
        tiles_patches.append({
            "assetName": expected_name,
            "pathId": pid,
            "originalSha256": orig_sha,
            "patchedSha256": patched_sha,
            "originalSize": len(orig_raw),
            "patchedSize": len(patched_raw),
            "ops": ops,
        })

    # =========================================================================
    # 6. Bundle 3: ui-visualtreeassets_assets_globalvisualtreeassetpreload.bundle
    #    CalendarFixtureCard_MaxRes & CalendarFixtureCard_MinRes:
    #    Wrap [1007] Header inside Compact Square Retro CRT FEA TV with:
    #      - Live match-venue stadium photo (hm_home -> fixture.HomeTeam)
    #      - 22 real official club TV logos at top-left (empty for other clubs)
    #      - Compact square bezel overlay (assets/fea-tv-frame-compact.png)
    # =========================================================================
    if not VANILLA_GLOBAL_BUNDLE.is_file():
        raise SystemExit(f"Vanilla FM27 global VTA bundle not found: {VANILLA_GLOBAL_BUNDLE}")

    env_glob = UnityPy.load(str(VANILLA_GLOBAL_BUNDLE))
    g_objs = {}
    g_orig_raws = {}
    g_trees = {}
    for obj in env_glob.objects:
        if obj.type.name == "MonoBehaviour" and obj.path_id in (
            PID_CAL_CARD_MAX,
            PID_CAL_CARD_MIN,
            PID_GLOBAL_TEMPLATES,
        ):
            g_objs[obj.path_id] = obj
            g_orig_raws[obj.path_id] = bytes(obj.get_raw_data())
            g_trees[obj.path_id] = obj.read_typetree()

    assert PID_CAL_CARD_MAX in g_objs and PID_CAL_CARD_MIN in g_objs and PID_GLOBAL_TEMPLATES in g_objs

    g_tpl_refs = g_trees[PID_GLOBAL_TEMPLATES]["references"]["RefIds"]
    g_tpl_remapper = copy.deepcopy(
        next(r for r in g_tpl_refs if r["type"]["class"] == "BindingRemapper/UxmlSerializedData")
    )
    g_tpl_stylesetter = copy.deepcopy(
        next(r for r in g_tpl_refs if r["type"]["class"] == "SIStyleSetter/UxmlSerializedData")
    )
    g_tpl_siimage = copy.deepcopy(
        next(r for r in g_tpl_refs if r["type"]["class"] == "SIImage/UxmlSerializedData")
    )

    def patch_calendar_card_tv(tt: dict, id_base: int) -> None:
        refs = tt["references"]["RefIds"]
        by_rid = {r["rid"]: r for r in refs}
        header_el = by_rid[1007]
        tpl_ve = copy.deepcopy(by_rid[header_el["data"]["m_SerializedData"]["rid"]])

        # Add compact TV stage class to [1007] Header
        if "hm-cal-tv-stage" not in header_el["data"]["m_Classes"]:
            header_el["data"]["m_Classes"].append("hm-cal-tv-stage")

        orig_header_kids = [c["rid"] for c in header_el["data"]["m_Children"]]
        assert len(orig_header_kids) == 2, f"Expected [Background, Content], got {orig_header_kids}"

        next_rid = max(r["rid"] for r in refs) + 20
        added: list[dict] = []

        def alloc2() -> tuple[int, int]:
            nonlocal next_rid
            a, b = next_rid, next_rid + 1
            next_rid += 2
            return a, b

        def make_ve_pair_g(
            el_rid: int,
            dt_rid: int,
            parent_rid: int,
            elem_id: int,
            name: str,
            classes: list[str],
            children: list[int],
            ignore_picking: bool = False,
        ) -> list[dict]:
            el = make_ve_asset(
                el_rid, parent_rid, elem_id, "UnityEngine.UIElements.VisualElement", classes, dt_rid, children
            )
            dt = copy.deepcopy(tpl_ve)
            dt["rid"] = dt_rid
            d = dt["data"]
            d["uxmlAssetId"] = elem_id
            d["name"] = name
            d["name_UxmlAttributeFlags"] = 1
            d["pickingMode"] = 1 if ignore_picking else 0
            d["pickingMode_UxmlAttributeFlags"] = 1 if ignore_picking else 0
            return [el, dt]

        r_shell_el, r_shell_dt = alloc2()
        r_clip_el, r_clip_dt = alloc2()
        r_stad_remap_el, r_stad_remap_dt = alloc2()
        r_stad_img_el, r_stad_img_dt = alloc2()
        r_bug_anc_el, r_bug_anc_dt = alloc2()
        r_club_remap_el, r_club_remap_dt = alloc2()
        r_bug_logo_el, r_bug_logo_dt = alloc2()
        r_bezel_el, r_bezel_dt = alloc2()

        # 22 chained SIStyleSetters for official club TV logos
        first_setter_rid = next_rid
        setter_parent = r_club_remap_el
        setter_chain: list[dict] = []
        for idx_ch, (slug, club_uid) in enumerate(TV_CHANNEL_CLUBS):
            s_el_rid, s_dt_rid = alloc2()
            next_child_rid = next_rid if idx_ch < len(TV_CHANNEL_CLUBS) - 1 else r_bug_logo_el
            eid = id_base + 100 + idx_ch
            s_el = make_ve_asset(
                s_el_rid,
                setter_parent,
                eid,
                "SI.Bindable.SIStyleSetter",
                ["hm-tv-bug-setter"],
                s_dt_rid,
                [next_child_rid],
            )
            s_dt = copy.deepcopy(g_tpl_stylesetter)
            s_dt["rid"] = s_dt_rid
            sd = s_dt["data"]
            sd["uxmlAssetId"] = eid
            sd["name"] = f"hm-cal-tv-setter-{slug}"
            sd["name_UxmlAttributeFlags"] = 1
            sd["pickingMode"] = 1
            sd["pickingMode_UxmlAttributeFlags"] = 1
            sd["BindFunction"] = {
                "m_target": {"m_guid": "140747f179a528b4b9e2447e9eb7122f"},
                "m_inputs": {
                    "m_variable": {
                        "m_argumentBytes": build_int_eq_style_args(
                            "hm_club.UniqueId", club_uid, f"hm-tv-ch-{slug}", ""
                        )
                    }
                },
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            }
            sd["BindFunction_UxmlAttributeFlags"] = 1
            setter_chain.extend([s_el, s_dt])
            setter_parent = s_el_rid

        # Reparent original [Background, Content] under r_clip_el
        for krid in orig_header_kids:
            by_rid[krid]["data"]["m_Parent"] = {"rid": r_clip_el}

        # Build compact square FEA TV shell
        added.extend(
            make_ve_pair_g(
                r_shell_el, r_shell_dt, 1007, id_base + 1, "hm-cal-tv-shell", ["hm-cal-tv-shell"], [r_clip_el, r_bezel_el]
            )
        )
        added.extend(
            make_ve_pair_g(
                r_clip_el,
                r_clip_dt,
                r_shell_el,
                id_base + 2,
                "hm-cal-tv-screen-clip",
                ["hm-cal-tv-screen-clip"],
                [r_stad_remap_el, orig_header_kids[0], orig_header_kids[1], r_bug_anc_el],
            )
        )

        # Live match-venue stadium background (hm_home -> fixture.HomeTeam)
        sr_el = make_ve_asset(
            r_stad_remap_el,
            r_clip_el,
            id_base + 3,
            "SI.Bindable.BindingRemapper",
            ["hm-fea-tv-stadium-wrap"],
            r_stad_remap_dt,
            [r_stad_img_el],
        )
        sr_dt = copy.deepcopy(g_tpl_remapper)
        sr_dt["rid"] = r_stad_remap_dt
        sr_dt["data"]["uxmlAssetId"] = id_base + 3
        sr_dt["data"]["name"] = "hm-cal-tv-stadium-remapper"
        sr_dt["data"]["name_UxmlAttributeFlags"] = 1
        sr_dt["data"]["pickingMode"] = 1
        sr_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
        sr_dt["data"]["Mappings"] = [{
            "m_serialisedType": 0,
            "from": "hm_home",
            "to": {"m_path": "fixture.HomeTeam"},
            "type": {"id": 1145176088},
        }]
        sr_dt["data"]["Mappings_UxmlAttributeFlags"] = 1

        si_el = make_ve_asset(
            r_stad_img_el,
            r_stad_remap_el,
            id_base + 4,
            "SI.Bindable.SIImage",
            ["hm-fea-tv-stadium-bg"],
            r_stad_img_dt,
            [],
        )
        si_dt = copy.deepcopy(g_tpl_siimage)
        si_dt["rid"] = r_stad_img_dt
        sid = si_dt["data"]
        sid["uxmlAssetId"] = id_base + 4
        sid["name"] = "hm-cal-tv-stadium-bg"
        sid["name_UxmlAttributeFlags"] = 1
        sid["pickingMode"] = 1
        sid["pickingMode_UxmlAttributeFlags"] = 1
        if "source" in sid:
            sid["source"] = {"m_FileID": 0, "m_PathID": 0}
            sid["source_UxmlAttributeFlags"] = 0
        if "scaleMode" in sid:
            sid["scaleMode"] = 1  # Unity ScaleMode.ScaleAndCrop (centered, fills TV glass cleanly)
            sid["scaleMode_UxmlAttributeFlags"] = 1
        if "ScaleMode" in sid:
            sid["ScaleMode"] = 1  # SIImage ScaleMode.ScaleAndCrop
            sid["ScaleMode_UxmlAttributeFlags"] = 1
        if "uv_UxmlAttributeFlags" in sid:
            sid["uv_UxmlAttributeFlags"] = 0
        sid["Binding"] = {
            "m_kind": 2,
            "m_direct": {"Path": {"m_path": ""}, "Nullable": 0},
            "m_visualFunction": {
                "m_target": {"m_guid": "6579775e848422d42a8a5ab277ded932"},
                "m_inputs": {
                    "m_variable": {
                        "m_argumentBytes": build_dyn_kit_image_args("hm_home.KitHome", 6, "hmstadium", False)
                    }
                },
                "m_outputs": {"m_variable": {"m_argumentBytes": []}},
            },
        }
        sid["Binding_UxmlAttributeFlags"] = 1
        added.extend([sr_el, sr_dt, si_el, si_dt])

        # Top-left 22-club official TV logo overlay (hm_club -> human.club)
        added.extend(
            make_ve_pair_g(
                r_bug_anc_el,
                r_bug_anc_dt,
                r_clip_el,
                id_base + 5,
                "hm-cal-tv-bug-anchor",
                ["hm-cal-tv-bug-anchor"],
                [r_club_remap_el],
                ignore_picking=True,
            )
        )
        cr_el = make_ve_asset(
            r_club_remap_el,
            r_bug_anc_el,
            id_base + 6,
            "SI.Bindable.BindingRemapper",
            ["hm-tv-bug-setter"],
            r_club_remap_dt,
            [first_setter_rid],
        )
        cr_dt = copy.deepcopy(g_tpl_remapper)
        cr_dt["rid"] = r_club_remap_dt
        cr_dt["data"]["uxmlAssetId"] = id_base + 6
        cr_dt["data"]["name"] = "hm-cal-tv-club-remapper"
        cr_dt["data"]["name_UxmlAttributeFlags"] = 1
        cr_dt["data"]["pickingMode"] = 1
        cr_dt["data"]["pickingMode_UxmlAttributeFlags"] = 1
        cr_dt["data"]["Mappings"] = [{
            "m_serialisedType": 0,
            "from": "hm_club",
            "to": {"m_path": "human.club"},
            "type": {"id": 1145176067},
        }]
        cr_dt["data"]["Mappings_UxmlAttributeFlags"] = 1
        added.extend([cr_el, cr_dt])
        added.extend(setter_chain)
        added.extend(
            make_ve_pair_g(
                r_bug_logo_el,
                r_bug_logo_dt,
                setter_parent,
                id_base + 7,
                "hm-tv-bug-logo",
                ["hm-tv-bug-logo"],
                [],
                ignore_picking=True,
            )
        )

        # Compact square CRT Bezel Overlay (click-through)
        added.extend(
            make_ve_pair_g(
                r_bezel_el,
                r_bezel_dt,
                r_shell_el,
                id_base + 8,
                "hm-cal-tv-bezel",
                ["hm-cal-tv-bezel"],
                [],
                ignore_picking=True,
            )
        )

        header_el["data"]["m_Children"] = [{"rid": r_shell_el}]
        refs.extend(added)

    patch_calendar_card_tv(g_trees[PID_CAL_CARD_MAX], 710276000)
    g_objs[PID_CAL_CARD_MAX].save_typetree(g_trees[PID_CAL_CARD_MAX])

    patch_calendar_card_tv(g_trees[PID_CAL_CARD_MIN], 710277000)
    g_objs[PID_CAL_CARD_MIN].save_typetree(g_trees[PID_CAL_CARD_MIN])

    patched_global_bytes = env_glob.file.save(packer="lz4")
    verify_glob = UnityPy.load(patched_global_bytes)
    global_meta = [
        (PID_CAL_CARD_MAX, "CalendarFixtureCard_MaxRes"),
        (PID_CAL_CARD_MIN, "CalendarFixtureCard_MinRes"),
    ]
    global_patches = []
    for pid, expected_name in global_meta:
        found = next((o for o in verify_glob.objects if o.type.name == "MonoBehaviour" and o.path_id == pid), None)
        assert found is not None, f"Reload missing {expected_name}"
        vt = found.read_typetree()
        assert vt["m_Name"] == expected_name
        patched_raw = bytes(found.get_raw_data())
        orig_raw = g_orig_raws[pid]
        assert patched_raw != orig_raw, f"{expected_name} did not change"
        ops = make_delta(orig_raw, patched_raw)
        assert apply_delta(orig_raw, ops) == patched_raw, f"Delta verification failed for {expected_name}"
        ins = sum(len(base64.b64decode(o["data"])) for o in ops if o["op"] == "insert")
        total_inserted += ins
        orig_sha = hashlib.sha256(orig_raw).hexdigest()
        patched_sha = hashlib.sha256(patched_raw).hexdigest()
        print(f"[OK] {expected_name}: {len(orig_raw)} -> {len(patched_raw)} bytes (+{ins} inserted bytes, {len(ops)} ops)")
        global_patches.append({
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
        "schema": 3,
        "format": "hm-vta-delta-v3",
        "bundles": [
            {
                "bundle": BUNDLE_NAME,
                "patches": gameworld_patches,
            },
            {
                "bundle": TILES_BUNDLE_NAME,
                "patches": tiles_patches,
            },
            {
                "bundle": GLOBAL_BUNDLE_NAME,
                "patches": global_patches,
            },
        ],
    }
    DELTA_OUT.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(
        f"[OK] Wrote Schema-3 multi-bundle clean-room delta: {DELTA_OUT} "
        f"({DELTA_OUT.stat().st_size:,} bytes, {total_inserted:,} total inserted bytes, 0 SI assets)"
    )


if __name__ == "__main__":
    main()
