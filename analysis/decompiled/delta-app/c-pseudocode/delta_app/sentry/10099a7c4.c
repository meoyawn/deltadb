// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::sentry::native::set_crash_thread_tags
// Address: 0x10099a7c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCs8hsSsqM5tuH_9delta_app6sentry6native21set_crash_thread_tags(struct_37 *a0,unsigned long a1,unsigned long a2,long **a3,struct_37 **a4,unsigned long a5) // return-dupe x2
{
  char v1 [16]; // d0 | q0 | q1 | stack - 0x100 | stack - 0x90 | stack - 0x98 | stack - 0xf8
  char v2 [16]; // d0 | q0 | stack - 0x78 | stack - 0x80 | stack - 0xd8 | stack - 0xe0
  char v3 [16]; // q0
  char v4 [16]; // q0
  char v5 [16]; // q0
  struct_37 *v6; // stack - 0x88 | x20 | x21 | x24 | x8
  struct_37 v7; // d0 | q0 | stack - 0x100 | stack - 0xa0 | x22 | x25 | x3
  struct_37 **v8; // d0 | stack - 0xd0 | x20 | x27 | x8
  struct_37 v9; // d1 | q1 | stack - 0xc0
  char v10 [9]; // stack - 0x69
  unsigned long *v11; // stack - 0xc8 | x0 | x19 | x20
  void *v12; // x0
  char (*v13)[16]; // x0 | x22
  void *v14; // x1
  unsigned long v15; // x2 | x8
  struct_37 *v16; // stack - 0x88 | x8
  long **v17; // tmp_ldxn | x8
  long *v18; // x8
  unsigned long v19; // x8
  long v20; // tmp_ldxn | x8 | x9
  unsigned long v21; // x9
  unsigned long v22; // x9
  unsigned long *v23; // x0 | x19 | x20
  struct_37 *v24; // stack - 0x88 | x0 | x21
  unsigned long *v25; // x22 | x24
  long **v26; // x23
  struct_37 *v27; // stack - 0x88 | x24
  struct_37 *v28; // stack - 0x88 | x1 | x20 | x23 | x25
  unsigned long v29; // d0 | stack - 0x100 | stack - 0x98
  unsigned long v30; // q0 | stack - 0x90 | stack - 0xf8
  char v31 [16]; // d0 | q0 | stack - 0x78 | stack - 0x80 | stack - 0xf0
  unsigned long v32; // d0 | stack - 0x80 | stack - 0xe0
  unsigned long v33; // q0 | stack - 0x78 | stack - 0xd8
  unsigned long *v34; // q0 | stack - 0xc8 | x0 | x10 | x19 | x20 | x9
  struct_37 v35; // q0 | stack - 0xb0 | x8
  unsigned long v36; // q0 | stack - 0x90 | stack - 0xf8
  unsigned long v37; // d0 | stack - 0x80
  unsigned long v38; // q0 | stack - 0x78
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8);
  if (v11) { // branch-flip
    v23 = v11;
    if (*(char *)&a0->field_0x8 != '\x02') {
      v8 = (struct_37 **)a0->field_0x0;
      v34 = (unsigned long)a0->field_0x8;
      v9 = a0[1];
      v35 = a0[2];
      v24 = &v7;
      v7 = (struct_37)(ZEXT816(1) << 0x40);
      v36 = 0;
      v37 = 0x10953ca78;
      v38 = 0x60000020;
      v6 = v24;
      if (!__RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v8,&v6)) {
        v30 = v36;
        v28 = (struct_37 *)v7.field_0x0;
        v29 = v7.field_0x8;
        v7 = a0[2];
        v6 = NULL;
        v37 = 1;
        v38 = 0;
        v9.field_0x0 = (long **)0x60000020;
        v34 = (unsigned long *)0x10953ca78;
        v8 = &v6;
        if (!__RNvXs8_NtCs3D23YHuNlAj_7deltadb7historyNtB5_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v7,&v8)) {
          *(unsigned long *)&v31[8] = v38;
          *(unsigned long *)v31 = v37;
          v27 = v6;
          goto label_10099a908;
        }
      }
label_10099accc:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10778ff38,0x37,v10,0x10953c378,0x10953caa8);
      goto label_10099acf0;
    }
    v28 = (struct_37 *)0xffffffffffffffff;
    v27 = (struct_37 *)0xffffffffffffffff;
label_10099a908:
    if (a1 & 1) { // branch-flip
      v7.field_0x8 = (unsigned long)a4;
      v7.field_0x0 = a3;
      a4 = &v6;
      v6 = NULL;
      v37 = 1;
      v38 = 0;
      v9.field_0x0 = (long **)0x60000020;
      v34 = (unsigned long *)0x10953ca78;
      v8 = a4;
      if (__RNvXs1_NtCs5yj3heXl1W2_12delta_common15cloud_thread_idNtB5_13CloudThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v7,&v8)) goto label_10099accc;
      v32 = v37;
      v33 = v38;
      v16 = v6;
    }
    else {
      v16 = (struct_37 *)0xffffffffffffffff;
    }
    *v11 = 0x10778fb98;
    v11[1] = 0x17;
    a4 = (struct_37 **)&v11[2];
    *a4 = v28;
    *(unsigned long *)&v1[8] = v30;
    *(unsigned long *)v1 = v29;
    *(char (*)[16])&v11[3] = *(unsigned __int128 *)v1;
    v11[5] = 0x10778fbaf;
    v11[6] = 0x1f;
    v11[7] = (unsigned long)v27;
    v11[8] = *(unsigned long *)v31;
    v11[9] = *(unsigned long *)&v31[8];
    v11[10] = 0x10778fbce;
    v11[0xb] = 0x15;
    v11[0xc] = (unsigned long)v16;
    *(unsigned long *)&v2[8] = v33;
    *(unsigned long *)v2 = v32;
    *(char (*)[16])&v11[0xd] = *(unsigned __int128 *)v2;
    v24 = (struct_37 *)__RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App14default_globalNtNtNtCs8hsSsqM5tuH_9delta_app6sentry6native14CrashReportingEB10_(a5);
    if ((v24->field_0x0 != (long **)0xffffffffffffffff) && (v24[1].field_0x0 == (long **)0x3)) {
      v25 = (unsigned long *)v24->field_0x8;
      v15 = v25[1];
      if ((v15 != v11[1]) || (v14 = (void *)*v11, v12 = (void *)*v25, memcmp(v12,v14,v15))) goto label_10099a9ac;
      v28 = *a4;
      if ((v25[2] != 0xffffffffffffffff) && (v28 != (struct_37 *)0xffffffffffffffff)) {
        v15 = v25[4];
        if ((v15 == v11[4]) && (v14 = (void *)v11[3], v12 = (void *)v25[3], !memcmp(v12,v14,v15))) goto label_10099ac00;
        goto label_10099a9ac;
      }
      if (((unsigned long)v28 & v25[2]) != 0xffffffffffffffff) goto label_10099a9ac;
label_10099ac00:
      v15 = v25[6];
      if ((v15 != v11[6]) || (v14 = (void *)v11[5], v12 = (void *)v25[5], memcmp(v12,v14,v15))) goto label_10099a9ac;
      if ((v25[7] != 0xffffffffffffffff) && (v11[7] != 0xffffffffffffffff)) {
        v15 = v25[9];
        if ((v15 == v11[9]) && (v14 = (void *)v11[8], v12 = (void *)v25[8], !memcmp(v12,v14,v15))) goto label_10099ac68;
        goto label_10099a9ac;
      }
      if ((v11[7] & v25[7]) != 0xffffffffffffffff) goto label_10099a9ac;
label_10099ac68:
      v15 = v25[0xb];
      if ((v15 != v11[0xb]) || (v14 = (void *)v11[10], v12 = (void *)v25[10], memcmp(v12,v14,v15))) goto label_10099a9ac;
      v15 = v25[0xc];
      v21 = v11[0xc];
      if ((v15 != 0xffffffffffffffff) && (v21 != 0xffffffffffffffff)) {
        v15 = v25[0xe];
        if ((v15 == v11[0xe]) && (v14 = (void *)v11[0xd], v12 = (void *)v25[0xd], !memcmp(v12,v14,v15))) goto label_10099ab44;
        goto label_10099a9ac;
      }
      goto label_10099acfc;
    }
  }
  else {
label_10099acf0:
    v28 = SUB168(__RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78),8);
    v15 = v19;
    v21 = v22;
label_10099acfc:
    v11 = v23;
    if ((v21 & v15) == 0xffffffffffffffff) goto label_10099ab44;
  }
label_10099a9ac:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8);
  if (v13) { // branch-flip
    v8 = (struct_37 **)*v11;
    v34 = (unsigned long)v11[1];
    if (v11[2] != -1) // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v9,a4);
    else {
      v9.field_0x0 = (long **)0xffffffffffffffff;
    }
    *(unsigned long *)&v3[8] = (unsigned long)v34;
    *(unsigned long *)v3 = (unsigned long)v8;
    *v13 = *(unsigned __int128 *)v3;
    *(struct_37 *)&v13[1] = v9;
    v20 = v11[7];
    *(long ***)v13[2] = v35.field_0x0;
    v8 = (struct_37 **)v11[5];
    v34 = (unsigned long)v11[6];
    if (v20 != -1) // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v9,&v11[7]);
    else {
      v9.field_0x0 = (long **)0xffffffffffffffff;
    }
    *(unsigned long *)&v4[8] = (unsigned long)v34;
    *(unsigned long *)v4 = (unsigned long)v8;
    *(char (*)[16])&v13[2][8] = *(unsigned __int128 *)v4;
    *(struct_37 *)&v13[3][8] = v9;
    v20 = v11[0xc];
    *(long ***)&v13[4][8] = v35.field_0x0;
    v8 = (struct_37 **)v11[10];
    v34 = (unsigned long)v11[0xb];
    if (v20 != -1) // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v9,&v11[0xc]);
    else {
      v9.field_0x0 = (long **)0xffffffffffffffff;
    }
    *(unsigned long *)&v5[8] = (unsigned long)v34;
    *(unsigned long *)v5 = (unsigned long)v8;
    v13[5] = *(unsigned __int128 *)v5;
    *(long ***)v13[6] = v9.field_0x0;
    *(unsigned long *)&v13[6][8] = v9.field_0x8;
    *(long ***)v13[7] = v35.field_0x0;
    v17 = v24->field_0x0;
    if (v17 != (long **)0xffffffffffffffff) {
      v26 = v24[1].field_0x0;
      if (v26) {
        v25 = (unsigned long *)(v24->field_0x8 + 0x18);
        do {
          if (1 <= (long)v25[-1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v25,v25[-1],1);
          v25 = &v25[5];
          v26 = (long **)((long)v26 + -1);
        } while (v26);
        v17 = v24->field_0x0;
      }
      if (v17)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24->field_0x8,(long)v17 * 0x28,8);
    }
    v24->field_0x0 = (long **)0x3;
    v24->field_0x8 = (unsigned long)v13;
    v24[1].field_0x0 = (long **)0x3;
    v18 = (long *)v24[1].field_0x8;
    if (!v18) {
      v28 = *a4;
label_10099ab44:
      if (1 <= (long)v28)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[3],v28,1);
      if (1 <= (long)v11[7])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[8],v11[7],1);
      if (1 <= (long)v11[0xc])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0xd],v11[0xc],1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x78,8);
      return;
    }
    v20 = *v18;
    *v18 = v20 + 1;
    if (0 <= v20) {
      v28 = (struct_37 *)v24[1].field_0x8;
      v8 = (struct_37 **)0x3;
      v9.field_0x0 = (long **)0x3;
      v34 = v11;
      v6 = v28;
      __RINvCshsjn5NEHUWB_7crashes8set_tagsReINtNtCshxvaOLs88l5_5alloc3vec3VecTBx_INtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBE_6string6StringEEEECs8hsSsqM5tuH_9delta_app(&v6,&v8);
      v17 = v28->field_0x0;
      v28->field_0x0 = (long **)((long)v17 + -1);
      LORelease();
      if (v17 != (long **)0x1)
        return;
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCsbsGshrb5f6t_10minidumper3ipc6client6ClientE9drop_slowCs8hsSsqM5tuH_9delta_app(&v6);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x78);
  }
  (*(void *)SoftwareBreakpoint(1,0x10099ad1c))(); // jump-as-call
  return;
}
