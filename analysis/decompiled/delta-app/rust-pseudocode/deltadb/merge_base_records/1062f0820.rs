// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::merge_base_records::BranchDiffBaseRef>::full_ref_name
// Address: 0x1062f0820; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb18merge_base_recordsNtB2_17BranchDiffBaseRef13full_ref_name(mut a0: *mut u64, mut a1: *mut struct_3, mut a2: i64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x40 | x1
  let mut v2: *mut i64; // sp | stack - 0x30 | x10 | x9
  let mut v3: u64; // stack - 0x38 | x2
  let mut v4: *mut *const (); // stack - 0x28
  let mut v5: *mut i64; // stack - 0x20 | x9
  let mut v6: *mut *const (); // stack - 0x18
  
  v2 = &mut v1;
  if (*a1).field_0x0 != 1 {
    v2 = &mut a1[2].field_0x8;
    v4 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10943d419,&mut v2);
    return;
  }
  if ((*a1).field_0x8 == 0 && (a2 != 0)) {
    v5 = &mut a1[2].field_0x8;
    v4 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v6 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v1 = a2;
    v3 = a3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10943d39a,&mut v2);
    return;
  }
  *a0 = 0xffffffffffffffff;
  return;
}
