// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::comment_reply::CommentReplyBlock>::reply_text
// Address: 0x1053bc75c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCsd3o7nXBhynO_6thread13comment_replyNtB2_17CommentReplyBlock10reply_text(unsigned long *a0,void *a1,unsigned long a2) // return-dupe x2
{
  long v1; // stack - 0x58 | x1
  void *v2; // x0 | x23
  void *v3; // x0 | x22
  long v4; // x1 | x21
  unsigned long v5; // x24
  unsigned __int128 v6; // x1:x0
  unsigned long v7; // stack - 0x50 | x20
  unsigned long v8; // stack - 0x48 | x1
  
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(&v1,a2,((unsigned long *)a1)[7],((unsigned long *)a1)[8]);
  v6 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(v7,v8);
  v4 = SUB168(v6,8);
  v2 = SUB168(v6,0);
  if (0 <= v4) goto label_1053bc7b0;
  v5 = 0;
  while( true ) {
    v2 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v5,v4);
label_1053bc7b0:
    if (!v4) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = 1;
    v3 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,1);
    if (v3) {
      memcpy(v3,v2,v4);
      *a0 = v4;
      a0[1] = (unsigned long)v3;
      a0[2] = v4;
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1); // return-dupe
      return;
    }
  }
  *a0 = 0;
  a0[1] = 1;
  a0[2] = 0;
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
  return;
}
