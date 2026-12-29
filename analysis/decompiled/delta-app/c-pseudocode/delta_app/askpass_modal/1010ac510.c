// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::askpass_modal::AskPassModal>::submit
// Address: 0x1010ac510; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app13askpass_modalNtB2_12AskPassModal6submit(void *a0,unsigned long a1,unsigned long a2,unsigned long a3)
{
  char v1; // tmp_ldwn | w8
  long v2; // stack - 0x90 | x8
  long *v3; // stack - 0x50 | x1 | x21 | x8
  char v4 [16]; // stack - 0x70
  char v5 [8]; // stack - 0x88
  long *v6; // stack - 0x98 | x21 | x8
  long v7; // tmp_ldxn | x8
  long *v8; // stack - 0x50 | stack - 0x98 | x21
  char v9; // wzr
  char v10 [16]; // q1 | stack - 0x80
  char v11 [16]; // q1 | stack - 0x60 | stack - 0x80
  unsigned long v12; // stack - 0x48
  
  v8 = ((long **)a0)[10];
  ((unsigned long *)a0)[10] = 0;
  if (!v8) {
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view19git_worktree_picker17GitWorktreePickerE4emitNtNtBa_6window12DismissEventEBZ_(a3); // return-dupe
    return;
  }
  v6 = v8;
  __RNvXs_NtCskcXK4d23cXF_7askpass18encrypted_passwordNtB4_17EncryptedPasswordINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(&v2,a1,a2);
  if (v2 != -1) {
    memcpy(&v11,&v10,0x10);
    __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCskcXK4d23cXF_7askpass18encrypted_password17EncryptedPasswordE4sendCs8hsSsqM5tuH_9delta_app(&v3,v8,v4);
    if ((v3 != (long *)0xffffffffffffffff) && (__RNvXNtCskcXK4d23cXF_7askpass18encrypted_passwordNtB2_17EncryptedPasswordNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3), v3))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v3,1);
    if (v2 == -1)
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
    ((unsigned long *)a0)[10] = 0;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view19git_worktree_picker17GitWorktreePickerE4emitNtNtBa_6window12DismissEventEBZ_(a3);
    return;
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
  *(char *)&v8[0xd] = 1;
  LOAcquire();
  v1 = *(char *)&v8[9];
  *(char *)&v8[9] = '\x01';
  LORelease();
  if (!v1) {
    v7 = v8[7];
    v8[7] = 0;
    *(char *)&v8[9] = v9;
    if (v7)
      (**(void **)(v7 + 8))(v8[8]);
  }
  LOAcquire();
  v1 = *(char *)&v8[0xc];
  *(char *)&v8[0xc] = '\x01';
  LORelease();
  if (v1) { // branch-flip
    v7 = *v6;
    *v6 = v7 + -1;
    LORelease();
    if (v7 != 1) goto label_1010ac628;
label_1010ac668:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCskcXK4d23cXF_7askpass18encrypted_password17EncryptedPasswordEE9drop_slowB1y_(&v6);
    v8 = ((long **)a0)[10];
    ((unsigned long *)a0)[10] = 0;
  }
  else {
    v7 = v8[10];
    v8[10] = 0;
    if (v7)
      (**(void **)(v7 + 0x18))(v8[0xb]);
    *(char *)&v8[0xc] = v9;
    v7 = *v6;
    *v6 = v7 + -1;
    LORelease();
    if (v7 == 1) goto label_1010ac668;
label_1010ac628:
    v8 = ((long **)a0)[10];
    ((unsigned long *)a0)[10] = 0;
  }
  v3 = v8;
  if (v8) {
    *(char *)&v8[0xd] = 1;
    LOAcquire();
    v1 = *(char *)&v8[9];
    *(char *)&v8[9] = '\x01';
    LORelease();
    if (!v1) {
      v7 = v8[7];
      v8[7] = 0;
      *(char *)&v8[9] = v9;
      if (v7)
        (**(void **)(v7 + 8))(v8[8]);
    }
    LOAcquire();
    v1 = *(char *)&v8[0xc];
    *(char *)&v8[0xc] = '\x01';
    LORelease();
    if (!v1) {
      v7 = v8[10];
      v8[10] = 0;
      if (v7)
        (**(void **)(v7 + 0x18))(v8[0xb]);
      *(char *)&v8[0xc] = v9;
    }
    v7 = *v3;
    *v3 = v7 + -1;
    LORelease();
    if (v7 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCskcXK4d23cXF_7askpass18encrypted_password17EncryptedPasswordEE9drop_slowB1y_(&v3);
    }
  }
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view19git_worktree_picker17GitWorktreePickerE4emitNtNtBa_6window12DismissEventEBZ_(a3);
  return;
}
