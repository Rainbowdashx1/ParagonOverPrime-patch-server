// Entry: 1416747a0
// Status: ok

undefined8 * FUN_1416747a0(longlong param_1,undefined8 *param_2)

{
  int iVar1;
  undefined8 uVar2;
  
  if (param_2 != (undefined8 *)(param_1 + 0x248)) {
    uVar2 = *(undefined8 *)(param_1 + 0x248);
    iVar1 = *(int *)(param_1 + 0x250);
    *(int *)(param_2 + 1) = iVar1;
    if ((iVar1 == 0) && (*(int *)((longlong)param_2 + 0xc) == 0)) {
      *(undefined4 *)((longlong)param_2 + 0xc) = 0;
      return param_2;
    }
    FUN_140863300(param_2,iVar1);
    memcpy(*param_2,uVar2,(longlong)iVar1 << 3);
  }
  return param_2;
}


