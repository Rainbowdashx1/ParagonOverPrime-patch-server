// Requested: 1435937d0
// Entry: 1435937d0
// End: 14359386b
// Status: ok

void FUN_1435937d0(longlong *param_1,longlong param_2)

{
  longlong lVar1;
  
  (**(code **)(*param_1 + 0x670))(param_1,param_1[0x4a]);
  param_1[0x4a] = param_2;
  if (param_2 == 0) {
    param_2 = 0;
    lVar1 = 0;
  }
  else {
    lVar1 = FUN_143abcba0();
    if ((*(int *)(*(longlong *)(param_2 + 0x10) + 0x38) < *(int *)(lVar1 + 0x38)) ||
       (*(longlong *)
         (*(longlong *)(*(longlong *)(param_2 + 0x10) + 0x30) + (longlong)*(int *)(lVar1 + 0x38) * 8
         ) != lVar1 + 0x30)) {
      lVar1 = param_1[0x4a];
      param_2 = 0;
    }
    else {
      lVar1 = param_1[0x4a];
    }
  }
  param_1[0x4c] = param_2;
  (**(code **)(*param_1 + 0x658))(param_1,lVar1);
                    /* WARNING: Could not recover jumptable at 0x000143593865. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x668))(param_1,param_1[0x4a]);
  return;
}

