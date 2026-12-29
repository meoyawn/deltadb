// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::history_retention::table_columns
// Address: 0x101c20a68; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app17history_retention13table_columns(mut a0: *mut u64, mut a1: u64, mut a2: *mut *const (), mut a3: u64, mut a4: u64) // return-dupe x2
{
  let mut v1: i64; // stack - 0x80 | stack - 0xa8 | x1 | x8
  let mut v2: i64; // stack - 0x58 | x1
  let mut v3: *mut i64; // stack - 0x40 | x19
  let mut v4: i64; // stack - 0x80 | x8
  let mut v5: *mut i64; // stack - 0x90 | x8
  let mut v6: i64; // x9
  let mut v7: i64; // stack - 0x78 | stack - 0xa0 | x0
  let mut v8: [u8; 8]; // q0 | stack - 0x70 | stack - 0x98 | x8
  let mut v9: u64; // stack - 0x60 | stack - 0x88 | x9
  let mut v10: i64; // stack - 0x78 | x0
  let mut v11: [u8; 16]; // q0 | stack - 0x70 | stack - 0x98
  let mut v12: u64; // stack - 0x60 | x9
  let mut v13: u64; // stack - 0x50 | x19
  let mut v14: u64; // stack - 0x48 | x2
  let mut v15: *mut *const (); // stack - 0x38
  
  __RNvNtCsf6Ugp14WWaS_9delta_app17history_retention16quote_identifier(&mut v1,a3,a4);
  v15 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v3 = &mut v1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x1093599c2,&mut v3);
  if v1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
  }
  (*a2)(&mut v4,a1,v13,v14,8,0);
  if v4 != -1 { // branch-flip
    v8._0_16_ = v11._0_16_;
    v9 = v12;
    v1 = v4;
    v7 = v10;
    v8._0_8_ = SUB168(v11._0_16_,0);
    v6 = v8._0_8_ as i64 * 0x28;
    __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtB6_5slice4iter4IterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENCNvNtCsf6Ugp14WWaS_9delta_app17history_retention13table_columns0ETNtNtCshxvaOLs88l5_5alloc6string6StringB3z_EINtNtB6_6result6ResultNtNtB6_7convert10InfallibleNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXso_B4j_IB4h_INtNtB3D_3vec3VecB3y_EB53_EINtNtNtB4_6traits7collect12FromIteratorIB4h_B3y_B53_EE9from_iterBQ_E0B5P_EB2A_(a0,v10,v10 + v6);
    v6 = *v5;
    *v5 = v6 + -1;
    if v6 + -1 == 0 {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v5);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(&mut v1);
    if v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1 * 0x28,8);
    }
    if v2 == 0 {
      return;
    }
  }
  else {
    *a0 = 0xffffffffffffffff;
    a0[1] = v10;
    if v2 == 0 {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v2,1);
  return;
}
