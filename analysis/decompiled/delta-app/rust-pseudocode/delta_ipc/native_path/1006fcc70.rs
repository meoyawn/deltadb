// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_ipc::native_path::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::SliceRead>>
// Address: 0x1006fcc70; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCslVgUnQAawMN_9delta_ipc11native_path11deserializeQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtBY_4read9SliceReadEECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64)
{
  let mut v1: u64; // stack - 0x50 | stack - 0x87 | w8 | w9 | x21
  let mut v2: i64; // d0 | stack - 0x48 | stack - 0x68 | x20 | x8
  let mut v3: u8; // stack - 0x50 | stack - 0x88 | w8
  let mut v4: i64; // stack - 0x50 | x0 | x20 | x21
  let mut v5: i64; // d0 | stack - 0x48 | stack - 0x68 | x20 | x8
  let mut v6: i64; // d0 | q0 | stack - 0x40 | stack - 0x60 | stack - 0xa0 | x8
  let mut v7: i64; // q0 | stack - 0x38 | stack - 0x58 | stack - 0x98 | x8
  let mut v8: u32; // stack - 0x4f | stack - 0x87 | w9
  let mut v9: [u8; 3]; // stack - 0x83
  let mut v10: i64; // stack - 0x48 | stack - 0x80 | x20 | x9
  let mut v11: i64; // q0 | stack - 0x40 | stack - 0x60 | x8
  let mut v12: i64; // stack - 0x38 | stack - 0x58 | x8
  let mut v13: i64; // d0 | q0 | stack - 0x40 | stack - 0x48 | stack - 0x60 | stack - 0x68 | x0 | x20 | x8 | x9
  let mut v14: i64; // d0 | q0 | stack - 0x40 | stack - 0x60 | stack - 0xa0 | x8
  let mut v15: i64; // q0 | stack - 0x38 | stack - 0x58 | stack - 0x98 | x8
  
  __RINvYQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtB9_4read9SliceReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer24___deserialize_content_v1NtNtNtNtCsjFGgHA0vjA4_5serde7private2de7content14ContentVisitorECs8hsSsqM5tuH_9delta_app(&mut v1);
  if v1 as u8 == 0xff {
// label_1006fcd08:
    a0[1] = v13;
    *a0 = -1;
    return;
  }
  v9 = ((v1 as u64) >> 0x28) as [u8; 3];
  v3 = v1 as u8;
  v10 = v13;
  v8 = v1._1_4_;
  __RINvXsD_NtNtNtCsjFGgHA0vjA4_5serde7private2de7contentINtB6_22ContentRefDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_strNtNtB22_5impls13StringVisitorECs8hsSsqM5tuH_9delta_app(&mut v2,&mut v3);
  if v2 != -1 { // branch-flip
    v13 = v2;
    v14 = v11;
    v15 = v12;
    v6 = v11;
    v7 = v12;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v3);
    v5 = v2;
  }
  else {
    v1 = 2;
    v13 = v11;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCslVgUnQAawMN_9delta_ipc11native_path11EncodedPathNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app(&mut v1);
    __RINvXsD_NtNtNtCsjFGgHA0vjA4_5serde7private2de7contentINtB6_22ContentRefDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtCslVgUnQAawMN_9delta_ipc11native_path1__NtB39_11EncodedPathNtB22_11Deserialize11deserialize9___VisitorECs8hsSsqM5tuH_9delta_app(&mut v1,&mut v3);
    v4 = v1;
    if v1 == 2 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCslVgUnQAawMN_9delta_ipc11native_path11EncodedPathNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app(&mut v1);
      v4 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs8hsSsqM5tuH_9delta_app(_data_did_not_match_any_variant_of_untagged_enum_EncodedPathnativeanswerrelevancethresholdlate_frameblocking_worktask_pollduration_msdepthactioninput_kindcaused_invalidationwindow_idinvalidationsrequest_layout_msprepaint_msphaseself_mspresentmeasurement_versiontriggerduring_active_useactive_msdirty_to_present_mssealed_bybusy_fractionevent_countsmall_poll_total_msdropped_eventsjournal_discontinuouscontributorscontributors_elided_,0x3b);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v3);
      v13 = v4;
      /* kuna: unstructured goto to label_1006fcd08 */ panic!("kuna: unstructured goto to label_1006fcd08");
    }
    v5 = v13;
    v6 = v14;
    v7 = v15;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v3);
    if (v4 == 1 && (v5 == -1)) {
      v4 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs8hsSsqM5tuH_9delta_app(0x10776c68d as *mut u8,0xc);
      *a0 = -1;
      a0[1] = v4;
      return;
    }
  }
  a0[1] = v6;
  a0[2] = v7;
  *a0 = v5;
  return;
}
