// Entry: 1438230b0
// Status: ok

void FUN_1438230b0(longlong *param_1)

{
  longlong lVar1;
  
  func_0x0001433a1cc0();
  lVar1 = (**(code **)(*param_1 + 0x638))(param_1);
  if ((((longlong *)param_1[0x26] != (longlong *)0x0) && (lVar1 != 0)) &&
     ((*(byte *)(lVar1 + 0x124) & 1) != 0)) {
    (**(code **)(*(longlong *)param_1[0x26] + 0x4b8))();
    FUN_14351d900(lVar1,param_1);
  }
  return;
}


