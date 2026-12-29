// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_list::ThreadList>::set_thread_children_visible
// Address: 0x1007b13a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList27set_thread_children_visible(void *a0,long *a1,char a2,unsigned long *a3)
{
  long **v1; // d0 | stack - 0x40 | stack - 0x80 | x8 | x9
  char v2; // stack - 0x81 | w2
  long *v3; // stack - 0x50 | x1
  long **v4; // stack - 0x40 | x8
  unsigned long v5; // x21
  long v6; // q0 | stack - 0x38 | stack - 0x78 | x8 | x9
  char v7 [16]; // q1 | stack - 0x70
  char v8 [16]; // q0 | stack - 0x60
  char *v9; // stack - 0x48 | x9
  long v10; // stack - 0x38 | x9
  
  v2 = a2; // branch-flip
  if (((unsigned char *)a0)[0x67c] & 1) {
    v1 = (long **)*a1;
    v6 = a1[1];
    *(unsigned __int128 *)v7 = *(char (*)[16])&a1[2];
    *(unsigned __int128 *)v8 = *(char (*)[16])&a1[4];
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIdbNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCs8hsSsqM5tuH_9delta_app((long)a0 + 0x2f0,&v1);
  }
  else {
    v6 = (long)a0 + 0x210;
    v5 = *a3;
    v9 = &v2;
    v4 = (long **)0xffffffffffffffff;
    v1 = &v3;
    *(unsigned long *)v7 = (unsigned long)&v4;
    v3 = a1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v5,(long)a0 + 0x210,0x10776bf22,0x1f,&v1,0x109530688);
    if (v4 == (long **)0xffffffffffffffff)
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10952f838); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v1 = v4;
    v6 = v10;
    __RNvXNtCsknDSj2gI8Pz_4gpui8executorINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEINtB2_7TaskExtuB1Q_E18detach_and_log_errCs8hsSsqM5tuH_9delta_app(&v1,v5,0x109534748);
  }
  __RNvMsc_NtCs8hsSsqM5tuH_9delta_app11thread_listNtB5_10ThreadList15rebuild_threads(a0,a3);
  return;
}
