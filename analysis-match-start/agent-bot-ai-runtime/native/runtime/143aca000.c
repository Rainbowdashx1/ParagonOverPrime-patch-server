// Entry: 143aca000
// Status: ok

void FUN_143aca000(longlong *param_1,longlong param_2)

{
  longlong lVar1;
  longlong lVar2;
  
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  lVar1 = param_1[0x4a];
  if (lVar1 != 0) {
    (**(code **)(*param_1 + 0x6f0))();
    lVar2 = param_1[0x4a];
    if (lVar2 != lVar1) {
      FUN_143ac8f00(param_1,lVar1);
      FUN_1411ad590(param_1 + 0x4e,lVar2);
    }
  }
  return;
}


