// Entry: 14361e4a0
// Requested addresses: 14361e4a0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_14361e4a0(undefined8 param_1,int param_2)

{
  longlong lVar1;
  undefined8 uVar2;
  int iVar3;
  longlong *plStack_18;
  int iStack_10;
  
  lVar1 = FUN_143a0ee00(_DAT_1462cb020,param_1,1);
  if (lVar1 != 0) {
    iVar3 = 0;
    func_0x000143a64130(lVar1,&plStack_18);
    for (; (-1 < iStack_10 && (iStack_10 < (int)plStack_18[1])); iStack_10 = iStack_10 + 1) {
      uVar2 = func_0x000141f8b2c0(*plStack_18 + (longlong)iStack_10 * 8);
      if (iVar3 == param_2) {
        return uVar2;
      }
      iVar3 = iVar3 + 1;
    }
  }
  return 0;
}


