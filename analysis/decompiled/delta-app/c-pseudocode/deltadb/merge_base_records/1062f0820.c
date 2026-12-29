// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::merge_base_records::BranchDiffBaseRef>::full_ref_name
// Address: 0x1062f0820; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs3D23YHuNlAj_7deltadb18merge_base_recordsNtB2_17BranchDiffBaseRef13full_ref_name(unsigned long *a0,struct_3 *a1,long a2,unsigned long a3)
{
  long v1; // stack - 0x40 | x1
  long *v2; // sp | stack - 0x30 | x10 | x9
  unsigned long v3; // stack - 0x38 | x2
  void *v4; // stack - 0x28
  long *v5; // stack - 0x20 | x9
  void *v6; // stack - 0x18
  
  v2 = &v1;
  if (a1->field_0x0 != 1) {
    v2 = &a1[2].field_0x8;
    v4 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10943d419,&v2);
    return;
  }
  if ((!a1->field_0x8) && (a2)) {
    v5 = &a1[2].field_0x8;
    v4 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v6 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v1 = a2;
    v3 = a3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10943d39a,&v2);
    return;
  }
  *a0 = 0xffffffffffffffff;
  return;
}
