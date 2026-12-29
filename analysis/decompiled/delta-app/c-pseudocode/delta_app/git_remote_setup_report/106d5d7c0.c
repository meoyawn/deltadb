// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::git_remote_setup_report
// Address: 0x106d5d7c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app23git_remote_setup_report(struct_3 *a0,unsigned long a1) // return-dupe x4
{
  char v1 [16]; // q0 | stack - 0xa0 | stack - 0xa8 | stack - 0xc0
  long v2 [2]; // stack - 0x470 | x0
  unsigned long v3; // stack - 0xa8
  unsigned long *v4; // stack - 0x90 | x23 | x8
  char v5 [296]; // stack - 0x320
  long v6; // stack - 0x450 | x20
  char v7 [296]; // stack - 0x1f0
  char v8 [288]; // stack - 0x440
  char v9 [17]; // stack - 0x71
  long v10; // x1
  char *v11; // x1
  void *v12; // pc | x20
  char *v13; // x0 | x22
  unsigned __int128 v14; // x1:x0
  long v15; // stack - 0x460 | x8
  long v16; // stack - 0x448 | x22
  char v17; // stack - 0x1f8
  char v18; // stack - 0xc8
  unsigned long v19; // stack - 0x98 | stack - 0xb0 | x8
  unsigned long v20; // stack - 0xa0
  unsigned long v21; // stack - 0x98 | x8
  long v22; // stack - 0x88 | x9
  unsigned int v23; // stack - 0x80
  unsigned int v24; // stack - 0x7c
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v2,a1);
  v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v2);
  v10 = SUB168(v14,8);
  v13 = SUB168(v14,0);
  if (v13) { // branch-flip
    do {
      v12 = *(void **)(v10 + 0x38);
      (*v12)(&v4,v13);
      if (v22 != 0x538599b255038b9e || v4 != (unsigned long *)0x9a7e0dd12dbb9b8b) { // branch-flip
        (*v12)(&v4,v13);
        if (v22 == -0x79c5a5bc7b0bf335 && v4 == (unsigned long *)0xd330901ee8743115) {
          v3 = 0;
          v20 = 1;
          v21 = 0;
          v23 = 0x60000020;
          v24 = 0;
          v22 = 0x1095538a8;
          v4 = &v3;
          if (__RNvXsl_NtCs3D23YHuNlAj_7deltadb3gitNtB5_23AmbiguousGitRemoteErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v13,&v4)) {
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,v9,0x1095517e8,0x1095538d8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          *(unsigned long *)&v1[8] = v20;
          *(unsigned long *)v1 = v3;
          v19 = v21;
          __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v7,v1,0x10954f5d8);
          v18 = 0;
          v11 = v7;
          goto label_106d5d954;
        }
        (*v12)(&v4,v13);
        if (((v22 == 0x2ea5f531bef56dd3 && v4 == (unsigned long *)0xdcd7c63a58933c4b) && (*v13 == '\x03')) && (__RNvCs8hsSsqM5tuH_9delta_app23git_remote_setup_report(&v6,*(long *)&v13[8] + 0x10), v6 != 2 || v16)) goto label_106d5d9d8;
      }
      else {
        v3 = 0;
        v20 = 1;
        v21 = 0;
        v23 = 0x60000020;
        v24 = 0;
        v22 = 0x1095538a8;
        v4 = &v3;
        if (__RNvXs_NtNtCs3D23YHuNlAj_7deltadb6client10repositoryNtB4_21MissingGitRemoteErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v13,&v4))
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,v9,0x1095517e8,0x1095538d8);
        *(unsigned long *)&v1[8] = v20;
        *(unsigned long *)v1 = v3;
        v19 = v21;
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v5,v1,0x10954f5f0);
        v17 = 0;
        v11 = v5;
label_106d5d954:
        memcpy(&v6,v11,0x130);
        if (v6 != 2 || v16) {
label_106d5d9d8:
          memcpy(&a0[1],v8,0x120);
          a0->field_0x0 = v6;
          a0->field_0x8 = v16;
          if (!v2[0])
            return;
          goto label_106d5da24;
        }
      }
      v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v2);
      v10 = SUB168(v14,8);
      v13 = SUB168(v14,0);
    } while (v13);
    a0->field_0x0 = 2;
    a0->field_0x8 = 0;
    if (!v2[0])
      return;
  }
  else {
    a0->field_0x0 = 2;
    a0->field_0x8 = 0;
    if (!v2[0])
      return;
  }
label_106d5da24:
  if (!v15)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v15 << 4,8);
  return;
}
