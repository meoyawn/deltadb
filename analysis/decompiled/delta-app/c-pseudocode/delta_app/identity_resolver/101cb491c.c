// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::identity_resolver::IdentityResolver>::new
// Address: 0x101cb491c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCsf6Ugp14WWaS_9delta_app17identity_resolverNtB2_16IdentityResolver3new(void *a0,unsigned int *a1,unsigned long a2,void *a3,struct_31 *a4,void *a5) // return-dupe x2
{
  unsigned int *v1; // stack - 0x100 | x0 | x19 | x25
  void *v2; // stack - 0xf8 | x2 | x22 | x24 | x27 | x8
  long v3; // stack - 0xe0 | x8
  unsigned long v4; // d0 | stack - 0xd0
  long v5; // tmp_ldxn | x0 | x21 | x8
  long v6; // tmp_ldxn | x8
  struct_32 *v7; // x0
  unsigned long v8; // tmp_ldxn | x11 | x8
  long *v9; // x23
  unsigned int *v10; // x0 | x19 | x25
  long *v11; // x26
  char v12 [16]; // q0 | stack - 0xf0 | x1:x0
  unsigned long v13; // d0 | stack - 0xf0
  unsigned long v14; // q0 | stack - 0xe8
  long v15; // stack - 0xd8 | x9
  unsigned long v16; // q0 | stack - 0xc8
  unsigned long v17; // d1 | stack - 0xc0
  unsigned long v18; // q1 | stack - 0xb8
  char v19 [16]; // q1 | stack - 0xb0
  char v20 [16]; // q0 | stack - 0xa0
  unsigned long v21; // d0 | stack - 0x90
  unsigned long v22; // q0 | stack - 0x88
  unsigned long v23; // d1 | stack - 0x80
  unsigned long v24; // q1 | stack - 0x78
  unsigned long v25; // stack - 0x70 | x9
  
  v12 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)a5 + 0x28,*a1,a1[1]);
  if ((!SUB168(v12,0)) || ((**(void **)(SUB168(v12,8) + 0x18))(&v3), v15 != 0x22a9e62a4aef519b || v3 != 0x24dcddb6fbfbadb6))
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",4,"delta_app::cloud_session::CloudSessionentity releasedfailed to decryptinternal error: entered unreachable codegithub_login",0x26,s_1095ea058); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v11 = *(long **)(SUB168(v12,0) + 0x430);
  v8 = v11[2];
  if (v8 <= 0xffffffffffffffef && !(v8 & 8)) {
    if (v11[2] == v8) {
      v11[2] = v8 + 0x10;
      goto label_101cb49e8;
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&v11[2],0);
label_101cb49e8:
  v10 = (unsigned int *)v11[0xc];
  v8 = v11[2];
  v11[2] = v8 - 0x10;
  LORelease();
  if ((v8 & 0xfffffffffffffff2) == 0x12) goto label_101cb4be4;
  v5 = *v11;
  *v11 = v5 + 1;
  v1 = a1;
  v2 = a0;
  while (a0 = a3, a1 = v10, 0 <= v5) {
    v8 = a4->field_0x10;
    if ((0xfffffffffffffff0 <= v8) || ((unsigned int)v8 >> 3 & 1)) {
label_101cb4a3c:
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock16lock_shared_slow(&a4->field_0x10,0);
    }
    else {
      if (a4->field_0x10 != v8) goto label_101cb4a3c;
      a4->field_0x10 = v8 + 0x10;
    }
    v5 = a4->field_0x38;
    v8 = a4->field_0x10;
    a4->field_0x10 = v8 - 0x10;
    LORelease();
    if ((v8 & 0xfffffffffffffff2) != 0x12) { // branch-flip
      v6 = a4->field_0x0;
      a4->field_0x0 = v6 + 1;
    }
    else {
      __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(&a4->field_0x10);
      v6 = a4->field_0x0;
      a4->field_0x0 = v6 + 1;
    }
    if (v6 <= -1) break;
    v9 = ((long **)a5)[0x4f];
    v6 = *v9;
    *v9 = v6 + 1;
    if (v6 < 0) break;
    v12 = *(char (*)[16])((long)a5 + 0x280);
    v6 = *((long **)a5)[0x51];
    *((long **)a5)[0x51] = v6 + 1;
    if (v6 < 0) break;
    a3 = ((void **)a5)[0x52];
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&v4,a5,s_1095ee050);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x390,0x10);
    if (v10) { // branch-flip
      *(long **)&v10[0xb4] = v11;
      *(unsigned int **)&v10[0xb6] = a1;
      *(unsigned long *)&v10[0xb8] = a2;
      *(void **)&v10[0xba] = a0;
      *(struct_31 **)&v10[0xbc] = a4;
      *(long **)&v10[0xbe] = v9;
      v13 = SUB168(v12,0);
      v14 = SUB168(v12,8);
      *(unsigned long *)&v10[0xc0] = v13;
      *(unsigned long *)&v10[0xc2] = v14;
      *(void **)&v10[0xc4] = a3;
      *(unsigned long *)&v10[0xde] = v25;
      *(unsigned long *)&v10[0xd6] = v21;
      *(unsigned long *)&v10[0xd8] = v22;
      *(unsigned long *)&v10[0xda] = v23;
      *(unsigned long *)&v10[0xdc] = v24;
      *(unsigned long *)&v10[0xc6] = v4;
      *(unsigned long *)&v10[200] = v16;
      *(unsigned long *)&v10[0xca] = v17;
      *(unsigned long *)&v10[0xcc] = v18;
      *(char (*)[16])&v10[0xce] = *(unsigned __int128 *)v19;
      *(char (*)[16])&v10[0xd2] = *(unsigned __int128 *)v20;
      *(char *)&v10[0xe0] = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = (struct_32 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
      if (v7) {
        v7->field_0x0 = v10;
        v7->field_0x8 = 0x1095ea500;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsf6Ugp14WWaS_9delta_app(v2,(long)a5 + 0x298,v7,0x1095e9f08,s_1095ee050);
        ((struct_31 **)v2)[2] = a4;
        ((long *)v2)[3] = v5;
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v1);
        v5 = *(long *)&v1[2];
        if (v5 == -1)
          return;
        v6 = *(long *)(v5 + 8);
        *(long *)(v5 + 8) = v6 + -1;
        LORelease();
        if (v6 == 1) {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,0x50,8);
          return;
        }
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x390);
      v10 = a1;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
label_101cb4be4:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock18unlock_shared_slow(&v11[2]);
    v5 = *v11;
    *v11 = v5 + 1;
    v1 = a1;
    v2 = a0;
  }
  (*(void *)SoftwareBreakpoint(1,0x101cb4c14))(); // jump-as-call
  return;
}
