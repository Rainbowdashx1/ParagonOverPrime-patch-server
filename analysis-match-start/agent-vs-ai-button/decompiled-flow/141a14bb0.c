// Entry: 141a14bb0
// Requested addresses: 141a14bb0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a14bb0(longlong param_1)

{
  int iVar1;
  longlong *plVar2;
  char cVar3;
  undefined1 uVar4;
  uint uVar5;
  undefined8 uVar6;
  longlong lVar7;
  uint uVar8;
  char acStackX_10 [8];
  undefined1 auStackX_18 [16];
  
  uVar6 = FUN_1414e04a0();
  cVar3 = FUN_1414ee2e0(uVar6);
  if ((cVar3 == '\0') && (lVar7 = func_0x000141445db0(param_1), *(char *)(lVar7 + 0x1f1) == '\0')) {
    uVar6 = func_0x0001414e1470(param_1);
    cVar3 = FUN_1414ee4d0(uVar6);
    if (cVar3 != '\0') {
      uVar6 = func_0x0001414e1470(param_1);
      acStackX_10[0] = FUN_1414ee5a0(uVar6);
      if (*(char *)(param_1 + 0x349) != '\0') {
        if (acStackX_10[0] != '\0') {
          return;
        }
        *(undefined1 *)(param_1 + 0x349) = 0;
        uVar4 = FUN_141a061f0(param_1,acStackX_10);
        FUN_141b82220(param_1,uVar4,0);
        if (*(char *)(param_1 + 0x349) != '\0') {
          return;
        }
      }
      acStackX_10[0] = '\0';
      auStackX_18[0] = 1;
      uVar4 = FUN_141a06350(param_1,auStackX_18,acStackX_10);
      FUN_141b82270(param_1,uVar4,uVar4);
      plVar2 = *(longlong **)(param_1 + 0x300);
      if (plVar2 != (longlong *)0x0) {
        iVar1 = *(int *)((longlong)plVar2 + 0xc);
        if (iVar1 < _DAT_1461958d4) {
          uVar8 = iVar1 >> 0x1f & 0xffff;
          uVar5 = iVar1 + uVar8;
          lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                  (longlong)(int)((uVar5 & 0xffff) - uVar8) * 0x18;
        }
        else {
          lVar7 = 0;
        }
        if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) {
          uVar6 = 1;
          if (*(char *)(param_1 + 0x368) == '\0') {
            uVar6 = 4;
          }
                    /* WARNING: Could not recover jumptable at 0x000141a14cea. Too many branches */
                    /* WARNING: Treating indirect jump as call */
          (**(code **)(*plVar2 + 0x280))(plVar2,uVar6);
          return;
        }
      }
    }
  }
  return;
}


