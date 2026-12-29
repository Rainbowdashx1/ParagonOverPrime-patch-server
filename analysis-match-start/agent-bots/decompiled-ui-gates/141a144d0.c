// Entry: 141a144d0
// Requested addresses: 141a145c9
// Status: ok

void FUN_141a144d0(longlong param_1)

{
  longlong *plVar1;
  undefined1 uVar2;
  longlong lVar3;
  undefined4 uVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 uVar8;
  longlong *plVar9;
  undefined8 uStack_58;
  int iStack_50;
  undefined4 uStack_4c;
  longlong *plStack_48;
  int iStack_40;
  undefined1 auStack_38 [16];
  
  lVar5 = FUN_1414e04a0();
  FUN_143156f60(*(undefined8 *)(param_1 + 0x840),&plStack_48);
  plVar1 = plStack_48 + iStack_40;
  plVar9 = plStack_48;
  if (plStack_48 != plVar1) {
    do {
      lVar3 = *plVar9;
      if (lVar3 != 0) {
        lVar6 = FUN_141abc790();
        if (((*(int *)(lVar6 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
            (*(longlong *)
              (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) +
              (longlong)*(int *)(lVar6 + 0x38) * 8) == lVar6 + 0x30)) &&
           (*(char *)(lVar3 + 0x261) != '\0')) {
          uStack_58 = 0;
          iStack_50 = *(int *)(lVar3 + 0x860);
          lVar6 = (longlong)iStack_50;
          uVar8 = *(undefined8 *)(lVar3 + 0x858);
          if (iStack_50 == 0) {
            uStack_4c = 0;
          }
          else {
            FUN_1408132f0(&uStack_58,iStack_50,0);
            func_0x0001443f7454(uStack_58,uVar8,lVar6 * 2);
          }
          lVar6 = FUN_1414e0510(*(undefined8 *)(lVar5 + 0xb0),&uStack_58,
                                *(undefined4 *)(lVar3 + 0x850));
          if (lVar6 != 0) {
            lVar7 = FUN_1414e04a0(param_1);
            uVar2 = *(undefined1 *)(lVar7 + 0x178);
            uVar8 = FUN_140805450(auStack_38,(undefined8 *)(lVar3 + 0x858));
            uVar4 = func_0x0001414e1030(lVar6);
            FUN_1414ebb60(lVar5,*(undefined1 *)(param_1 + 0x858),uVar4,uVar8,uVar2);
            if (plStack_48 == (longlong *)0x0) {
              return;
            }
            goto LAB_141a145f0;
          }
        }
      }
      plVar9 = plVar9 + 1;
    } while (plVar9 != plVar1);
  }
  if (plStack_48 != (longlong *)0x0) {
LAB_141a145f0:
    FUN_141ca4720(plStack_48);
  }
  return;
}


