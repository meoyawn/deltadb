// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::subagent_view::SubagentView>::build_context_window_menu
// Address: 0x1010ae320; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB2_12SubagentView25build_context_window_menu(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) // return-dupe x2
{
  let mut v1: i64; // x0
  let mut v2: [u8; 16]; // q0 | stack - 0x48 | stack - 0x4c | stack - 0x50 | stack - 0x80
  let mut v3: i32; // stack - 0x60 | stack - 0x90 | w23
  let mut v4: i32; // stack - 0x60 | w23
  let mut v5: *mut u8; // sp | stack - 0x70
  let mut v6: u8; // stack - 0x61 | w8
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: u32; // stack - 0x5c | stack - 0x8c
  let mut v9: u32; // stack - 0x58 | stack - 0x88
  let mut v10: u32; // stack - 0x54 | stack - 0x84
  let mut v11: u32; // stack - 0x50 | stack - 0x80
  let mut v12: [u8; 12]; // stack - 0x7c
  let mut v13: u32; // stack - 0x5c
  let mut v14: u32; // stack - 0x58
  let mut v15: u32; // stack - 0x54
  let mut v16: u32; // stack - 0x50
  let mut v17: u32; // stack - 0x4c
  let mut v18: u64; // stack - 0x48
  
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v4);
  if v4 == 0 {
    __RINvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB6_11ContextMenu16build_persistentNCNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB1v_12SubagentView25build_context_window_menu0EB1x_(a0,a2,a3,a1); // tail-call
    return;
  }
  v9 = v14;
  v8 = v13;
  v10 = v15;
  v2._4_4_ = v17;
  v2._0_4_ = v16;
  v2._8_8_ = v18;
  v12._0_12_ = SUB1612(v2._0_16_,4);
  v11 = v16;
  __RINvMs6_NtNtCsEUXNfmgVVH_2ui10components12context_menuNtB6_11ContextMenu16build_persistentNCNvMNtCs8hsSsqM5tuH_9delta_app13subagent_viewNtB1v_12SubagentView25build_context_window_menu0EB1x_(a0,a2,a3,a1);
  v3 = v4;
  v6 = 0;
  v13 = ((&mut v5 as u64) >> 0x20) as u32;
  v4 = &mut v5 as i32;
  v15 = ((a0 as u64) >> 0x20) as u32;
  v14 = a0 as u32;
  v17 = ((&mut v6 as u64) >> 0x20) as u32;
  v16 = SUB84(&mut v6,0);
  v5 = &mut v3;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a0,0x107bbc2b8,0x29,&mut v4,0x109578638);
  if v6 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_109577ae0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
  v1 = CONCAT44(v10,v9);
  if v1 == -1 {
    return;
  }
  v7 = *((v1 + 8) as *mut i64);
  *((v1 + 8) as *mut i64) = v7 + -1;
  LORelease();
  if v7 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,0x50,8);
  return;
}
