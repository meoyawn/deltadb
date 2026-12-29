// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::upload_state_label
// Address: 0x100c624a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app18upload_state_label(unsigned long *a0,struct_42 *a1)
{
  unsigned long v1; // d0 | stack - 0x38
  unsigned long v2; // x0
  unsigned long v3; // x1
  long v4; // x8 | x9
  unsigned long v5; // q0 | stack - 0x30
  unsigned long v6; // stack - 0x28 | x8
  
  v4 = a1->field_0x0 - 10;
  if (a1->field_0x0 <= 9)
    v4 = 7;
  if (4 <= v4) { // branch-flip
    if ((unsigned long)(v4 - 6U) <= 1) {
      *(char *)a0 = 0xff;
      return;
    }
    if (v4 != 4) { // branch-flip
      if (a1->field_0x8 != 0xffffffffffffffff) {
        __RNvNtCs5yj3heXl1W2_12delta_common11thread_view27history_load_progress_label(&v1,&a1->field_0x8);
        goto label_100c6257c;
      }
label_100c62568:
      v2 = 0x10780957e;
      v3 = 10;
    }
    else {
      v2 = 0x10780956c;
      v3 = 0x12;
    }
  }
  else if (2 <= (unsigned long)(v4 - 2U)) { // branch-flip
    if (!v4) goto label_100c62568;
    v2 = 0x107809547;
    v3 = 0x19;
  }
  else {
    v2 = 0x107809560;
    v3 = 0xc;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v1,v2,v3);
label_100c6257c:
  *a0 = v1;
  a0[1] = v5;
  a0[2] = v6;
  return;
}
