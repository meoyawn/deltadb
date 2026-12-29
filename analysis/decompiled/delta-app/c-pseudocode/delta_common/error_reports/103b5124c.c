// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::error_reports::connectivity_error_report
// Address: 0x103b5124c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common13error_reports25connectivity_error_report(void *a0,long *a1,long *a2,unsigned long a3,long *a4,unsigned long a5)
{
  long *v1; // stack - 0x268 | x1
  char v2 [24]; // stack - 0x1e8
  long **v3; // stack - 0x1b0 | x8
  long *v4; // stack - 0x258 | x3
  char v5 [24]; // stack - 0x248
  long *v6; // stack - 0x1b8 | x10
  char v7 [24]; // stack - 0x80
  char v8 [72]; // stack - 0x68
  char v9 [24]; // stack - 0x218
  char v10 [24]; // stack - 0x200
  char v11 [24]; // stack - 0x1d0
  char v12 [24]; // stack - 0x230
  unsigned long v13; // x0
  unsigned long v14; // x1
  long v15; // x8
  unsigned long v16; // stack - 0x260 | x2
  unsigned long v17; // stack - 0x250 | x4
  void *v18; // stack - 0x1a8
  
  v1 = a2; // branch-flip
  v16 = a3;
  v4 = a4;
  v17 = a5;
  if (*a1) {
    if (*a1 != 1) {
      v6 = &a1[1];
      v3 = &v6;
      v18 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb6remote24HistoryUnavailableReasonNtB6_5Debug3fmtCs5yj3heXl1W2_12delta_common;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x1093ba66a,&v3);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringEB3_(&v3,v7,0x1097673b0);
      v13 = 0x1082a1c22;
      v14 = 0x20;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v8,v13,v14); // return-dupe
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&v3,0x1082a17cb,10,v8);
      return;
    }
    v15 = a1[1];
    if (v15 <= 1) {
      if (v15) { // branch-flip
        v3 = &v1;
        v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v12,0x1093ba601,&v3);
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringEB3_(&v3,v12,0x109767350);
        v13 = 0x1082a1bbf;
        v14 = 0x17;
      }
      else {
        v3 = &v1;
        v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x1093ba5dd,&v3);
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringEB3_(&v3,v9,0x109767338);
        v13 = 0x1082a1bab;
        v14 = 0x14;
      }
label_103b514dc:
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v8,v13,v14);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&v3,0x1082a17cb,10,v8);
      ((char *)a0)[0x128] = 0;
      return;
    }
    if (v15 == 2) {
      v3 = &v1;
      v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v10,0x1093ba61a,&v3);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringEB3_(&v3,v10,0x109767368);
      v13 = 0x1082a1bd6;
      v14 = 0x1e;
      goto label_103b514dc;
    }
    if (v15 != 3) {
      v6 = &a1[2];
      v3 = &v6;
      v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRINtNtCshxvaOLs88l5_5alloc4sync3ArceENtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x1093ba651,&v3);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringEB3_(&v3,v11,0x109767398);
      v13 = 0x1082a1c0a;
      v14 = 0x18;
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v8,v13,v14);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&v3,0x1082a17cb,10,v8);
      return;
    }
    v3 = &v1;
    v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x1093ba62f,&v3);
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringEB3_(&v3,v2,0x109767380);
    v13 = 0x1082a1bf4;
  }
  else {
    v3 = &v4;
    v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs5yj3heXl1W2_12delta_common;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x1093ba5bb,&v3);
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringEB3_(&v3,v5,0x109767320);
    v13 = 0x1082a1b95;
  }
  v14 = 0x16;
  __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v8,v13,v14);
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&v3,0x1082a17cb,10,v8);
  return;
}
