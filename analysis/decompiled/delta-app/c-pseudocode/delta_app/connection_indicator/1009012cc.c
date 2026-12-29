// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::connection_indicator::summary_wording
// Address: 0x1009012cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app20connection_indicator15summary_wording(void *a0,long *a1)
{
  long *v1; // stack - 0x50 | x8
  long v2; // stack - 0x48 | x1
  char *v3; // sp | stack - 0x30
  unsigned long v4; // x0
  unsigned long v5; // x1
  char v6; // w8
  long v7; // x8
  unsigned long v8; // stack - 0x40 | x20
  unsigned long v9; // stack - 0x38 | x1
  void *v10; // stack - 0x28
  
  v3 = &v1;
  v7 = *a1;
  if (3 <= v7) { // branch-flip
    if (4 < v7) {
      if (v7 != 5) { // branch-flip
        v1 = &a1[1];
        v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x10935f99f,&v3);
        v4 = 0x10778e0c0;
        v5 = 0xf;
      }
      else {
        v1 = &a1[1];
        v10 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        v3 = &v1;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x10935f987,&v3);
        v4 = 0x10778e0af;
        v5 = 0x11;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,v4,v5);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((long)a0 + 0x18,v8,v9);
      if (v2)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v2,1);
label_1009014ac:
      v6 = 3;
      goto label_1009014b0;
    }
    if (v7 != 3) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e087,9);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((long)a0 + 0x18,0x10778e090,0x1f);
      v6 = 1;
      goto label_1009014b0;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e05f,10);
    v4 = 0x10778e069;
    v5 = 0x1e;
  }
  else {
    if (!v7) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778dfef,7);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((long)a0 + 0x18,0x10778dff6,0x1d);
      goto label_1009014ac;
    }
    if (v7 == 1) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e013,10);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((long)a0 + 0x18,0x10778e01d,0x1b);
      ((char *)a0)[0x58] = 0;
      ((char *)a0)[0x30] = 0xff;
      return;
    }
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,0x10778e038,10);
    v4 = 0x10778e042;
    v5 = 0x1d;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new((long)a0 + 0x18,v4,v5);
  v6 = 2;
label_1009014b0:
  ((char *)a0)[0x58] = v6;
  ((char *)a0)[0x30] = 0xff;
  return;
}
