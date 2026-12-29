// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::process_memory_telemetry::start
// Address: 0x100dfc6e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app24process_memory_telemetry5start(void *a0)
{
  int v1; // stack - 0x68 | w1 | w22 | w25
  char v2 [16]; // q0 | stack - 0x168
  long *v3; // stack - 0x160 | stack - 0x170 | x20 | x8
  unsigned int v4; // stack - 0x74 | w0 | w20
  long v5; // stack - 0x70 | x0 | x21
  char v6 [48]; // stack - 0xe8
  char v7 [56]; // stack - 0x128
  long *v8 [4]; // stack - 0x148 | x8
  long v9; // tmp_ldxn | x8
  unsigned long v10; // stack - 0x168 | x0 | x20 | x22 | x23
  long v11; // stack - 0x70 | tmp_ldxn | x0 | x21 | x8 | x9
  char (*v12)[16]; // x0 | x21
  long *v13; // stack - 0x170 | x0 | x20 | x22
  struct_154 *v14; // x0 | x20
  struct_153 *v15; // x0 | x19
  unsigned long v16; // x1
  char v17 [16]; // d0 | q0 | stack - 0x180
  char v18 [12]; // w1:x0
  char v19 [12]; // w1:x0
  unsigned long v20; // stack - 0x168 | x22
  long *v21; // stack - 0x160 | x8
  int v22; // stack - 0xf0 | w8
  unsigned long v23; // stack - 0xb8 | x26
  unsigned int v24; // stack - 0x66 | stack - 0x68 | w1 | w22
  
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System3new(&v3);
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System24refresh_memory_specifics(&v3,1,0);
  v10 = __RNvNtCs82bWklYMk3w_3std7process2id();
  v24 = (unsigned int)((unsigned short *)&v24)[1] << 0x10;
  v5 = 0x1000000;
  v4 = (int)v10;
  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System27refresh_processes_specifics(&v3,&v4,1,1,&v5);
  v18 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v5 = SUB128(v18,0);
  v24 = SUB124(v18,8);
  v11 = __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System7process(&v3,v10);
  if (v11) // branch-flip
    v16 = *(unsigned long *)(v11 + 0xf0);
  else {
    v16 = 0;
  }
  v19 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant11checked_sub(&v5,v16,0);
  v1 = SUB124(v18,8);
  v11 = SUB128(v18,0);
  if (SUB124(v19,8) != -1) {
    v1 = SUB124(v19,8);
    v11 = SUB128(v19,0);
  }
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3PidNtBR_7ProcessEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v6);
  if (v22 != -2) { // branch-flip
    __RNvXs_NtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple5macos6systemNtB4_20ProcessorCpuLoadInfoNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v7);
    v9 = *v8[0];
    *v8[0] = v9 + -1;
    LORelease();
    if (v9 != 1) goto label_100dfc7cc;
label_100dfc9d8:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple3cpu7CpuDataE9drop_slowBO_(v8);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v3);
  }
  else {
    v9 = *v8[0];
    *v8[0] = v9 + -1;
    LORelease();
    if (v9 == 1) goto label_100dfc9d8;
label_100dfc7cc:
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v3);
  }
  if (v3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,(long)v3 * 0x60,8);
  v18 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd0,0x10);
  if (v12) { // branch-flip
    *(unsigned long *)&v17[8] = 1;
    *(unsigned long *)v17 = 1;
    *v12 = *(unsigned __int128 *)v17;
    v12[1][0] = 0;
    *(unsigned long *)v12[2] = 2;
    *(unsigned long *)&v12[2][8] = 0;
    *(long *)v12[10] = v11;
    *(int *)&v12[10][8] = v1;
    *(unsigned long *)v12[0xb] = v23;
    *(int *)&v12[0xb][8] = v10;
    *(long *)v12[0xc] = SUB128(v18,0);
    *(int *)&v12[0xc][8] = SUB124(v18,8);
    v11 = *(long *)*v12;
    *(long *)*v12 = v11 + 1;
    if (v11 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x100dfca24))(); // jump-as-call, return-dupe
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8);
    if (!v13) goto label_100dfca08;
    *v13 = (long)v12;
    __RNvMs_NtCsknDSj2gI8Pz_4gpui12subscriptionINtB4_13SubscriberSetuINtNtCshxvaOLs88l5_5alloc5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQL0_NtNtB6_3app3AppEEp6OutputINtNtB1I_3pin3PinIB10_DNtNtNtB1I_6future6future6Futurep6OutputuEL_EEEL_EE6insertCs8hsSsqM5tuH_9delta_app(&v3,(long)a0 + 0x3d8,v13,0x109554ab0);
    v10 = v20;
    v13 = v3;
    v3 = v21;
    *(char *)&v21[2] = 1;
    v11 = *v21;
    *v21 = v11 + -1;
    if (!(v11 + -1))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell4CellNtNtCsknDSj2gI8Pz_4gpui8platform17TextRenderingModeEE9drop_slowB1f_(&v3);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(v13,v10);
    v13 = ((long **)a0)[0x4f];
    v11 = *v13;
    *v13 = v11 + 1;
    if (v11 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x100dfca24))();
      return;
    }
    *(unsigned __int128 *)v17 = *(char (*)[16])((long)a0 + 0x280);
    v11 = *((long **)a0)[0x51];
    *((long **)a0)[0x51] = v11 + 1;
    if (v11 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x100dfca24))();
      return;
    }
    v10 = ((unsigned long *)a0)[0x52];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = (struct_154 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
    if (v14) {
      v14->field_0x0 = v13;
      *&v14->field_0x8 = *(unsigned __int128 *)v17;
      v14->field_0x18 = v10;
      v14->field_0x20 = v12;
      v14->field_0x38 = 0;
      __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&v3,(long)a0 + 0x278,2);
      v18 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = (struct_153 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
      if (!v15)
        __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v15->field_0x0 = 0x109525be8;
      v15->field_0x8 = 0x111;
      v15->field_0x10 = 0;
      v15->field_0x20 = 0;
      v15->field_0x28 = s_109560558;
      v15->field_0x30 = SUB128(v18,0);
      v15->field_0x38 = SUB124(v18,8);
      *(unsigned long *)&v2[8] = v20;
      *(unsigned long *)v2 = (unsigned long)v3;
      *(char (*)[16])&v15->field_0x3c[4] = *(unsigned __int128 *)v2;
      v15->field_0x50 = v21;
      v15->field_0x58 = (unsigned long *)v14;
      v15->field_0x60 = 0x109560538;
      __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECs8hsSsqM5tuH_9delta_app(v15,0);
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskzE6detachCs8hsSsqM5tuH_9delta_app(1,v15);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0xd0);
label_100dfca08:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  (*(void *)SoftwareBreakpoint(1,0x100dfca24))();
  return;
}
