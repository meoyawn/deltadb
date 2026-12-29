// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::error_reports::shared_thread_lookup_error_report
// Address: 0x103b51510; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common13error_reports33shared_thread_lookup_error_report(void *a0,unsigned long *a1) // return-dupe x4
{
  unsigned long v1; // stack - 0x1c0
  char v2 [72]; // stack - 0x88
  long *v3; // stack - 0x1b0 | x20 | x21
  char *v4; // x0
  unsigned long v5; // x1
  unsigned long v6; // stack - 0x1b8 | x20 | x21 | x8
  long v7; // tmp_ldxn | x8 | x9
  long *v8; // stack - 0x1b0 | x20
  long *v9; // stack - 0x1b0 | x21
  unsigned long v10; // stack - 0x1b8 | x20 | x21
  unsigned long v11; // stack - 0x1a8 | x8
  
  v6 = *a1;
  v7 = v6 - 6;
  if (v6 <= 5)
    v7 = 2;
  if (2 <= v7) { // branch-flip
    if (v7 == 2) {
      if ((long)v6 <= 2) {
        if (v6) {
          if (v6 != 1) { // branch-flip
            v6 = a1[1];
            v11 = 0;
            if (4 <= v6)
              v11 = v6 - 4;
            if (v11) { // branch-flip
              if (v11 != 1) { // branch-flip
                v8 = (long *)a1[2];
                v7 = *v8;
                *v8 = v7 + 1;
                if (v7 < 0) {
                  (*(void *)SoftwareBreakpoint(1,0x103b51828))(); // jump-as-call, return-dupe
                  return;
                }
                v11 = a1[3];
                v6 = 6;
              }
              else {
                v6 = 5;
              }
            }
            else if (v6 == 4) {
              v8 = (long *)a1[2];
              v7 = *v8;
              *v8 = v7 + 1;
              if (v7 < 0) {
                (*(void *)SoftwareBreakpoint(1,0x103b51828))();
                return;
              }
              v11 = a1[3];
              v6 = 4;
            }
            v1 = 2;
            v10 = v6;
            v3 = v8;
            __RNvNtCs5yj3heXl1W2_12delta_common13error_reports25connectivity_error_report(a0,&v1,"open this shared threadTry joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity",0x17,"Try joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity",0x12);
            v7 = 0;
            if (v6 > 3)
              v7 = v6 - 4;
            if (v7) { // branch-flip
              if (v7 == 1)
                return;
            }
            else if (v6 <= 3)
              return;
            v7 = *v8;
            *v8 = v7 + -1;
            LORelease();
          }
          else {
            v6 = a1[1];
            v11 = 1;
            if (v6 == 4) {
              v9 = (long *)a1[2];
              v7 = *v9;
              *v9 = v7 + 1;
              if (v7 < 0) {
                (*(void *)SoftwareBreakpoint(1,0x103b51828))();
                return;
              }
              v11 = a1[3];
            }
            v1 = 1;
            v10 = v6;
            v3 = v9;
            __RNvNtCs5yj3heXl1W2_12delta_common13error_reports25connectivity_error_report(a0,&v1,"open this shared threadTry joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity",0x17,"Try joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity",0x12);
            if (v6 <= 3)
              return;
            v7 = *v9;
            *v9 = v7 + -1;
            LORelease();
          }
          if (v7 != 1)
            return;
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v3);
          return;
        }
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&v1,"Delta lost its server connection while opening this thread. Try again.shared_thread_disconnectedopen this shared threadTry joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity",0x46,0x1097673f8);
        v4 = "shared_thread_disconnectedopen this shared threadTry joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity";
        v5 = 0x1a;
        goto label_103b51578;
      }
      if ((v6 != 5) && (v6 == 4)) {
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&v1,"The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity",0x36,0x109767410);
        v4 = "shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity";
        v5 = 0x1b;
        __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v2,v4,v5); // return-dupe
        __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&v1,0x1082a17cb,10,v2);
        return;
      }
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&v1,"Delta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity",0x48,0x109767428);
    v4 = "shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity";
    v5 = 0x25;
  }
  else {
    if (!v7) {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&v1,0x1082a1c42,0x3b,0x1097673c8);
      v4 = "shared_thread_not_visibleThis shared thread’s saved data is missing.shared_thread_data_missingDelta lost its server connection while opening this thread. Try again.shared_thread_disconnectedopen this shared threadTry joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity";
      v5 = 0x19;
label_103b51578:
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v2,v4,v5);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&v1,0x1082a17cb,10,v2);
      ((char *)a0)[0x128] = 0;
      return;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&v1,0x1082a1c96,0x2d,0x1097673e0);
    v4 = "shared_thread_data_missingDelta lost its server connection while opening this thread. Try again.shared_thread_disconnectedopen this shared threadTry joining again.The server couldn\'t open this thread. Try again later.shared_thread_lookup_failedDelta couldn\'t open this thread because the server response was invalid.shared_thread_lookup_invalid_responseOne of this thread\'s projects was never registered with Delta, usually because it has no Git remote, so this thread can\'t be joined. Please ask the thread\'s owner to add a remote to that project and share it again, or continue in a new thread.shared_thread_repository_unregisteredactor_identity";
    v5 = 0x1a;
  }
  __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v2,v4,v5);
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&v1,0x1082a17cb,10,v2);
  return;
}
