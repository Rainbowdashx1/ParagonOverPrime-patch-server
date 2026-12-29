// Entry: 141a019e0
// Requested addresses: 141a019e0
// Status: ok

void FUN_141a019e0(longlong *param_1)

{
  longlong *plVar1;
  undefined1 uVar2;
  longlong lVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong *plVar7;
  undefined8 uStack_48;
  int iStack_40;
  undefined4 uStack_3c;
  longlong *plStack_38;
  int iStack_30;
  
  lVar4 = FUN_1414e04a0(*param_1);
  FUN_143156f60(*(undefined8 *)(*param_1 + 0x840),&plStack_38);
  plVar1 = plStack_38 + iStack_30;
  plVar7 = plStack_38;
  if (plStack_38 != plVar1) {
    do {
      lVar3 = *plVar7;
      if (lVar3 != 0) {
        lVar5 = FUN_141abc790();
        if (((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
            (*(longlong *)
              (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) +
              (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30)) &&
           (*(char *)(lVar3 + 0x261) != '\0')) {
          uStack_48 = 0;
          iStack_40 = *(int *)(lVar3 + 0x860);
          lVar5 = (longlong)iStack_40;
          uVar6 = *(undefined8 *)(lVar3 + 0x858);
          if (iStack_40 == 0) {
            uStack_3c = 0;
          }
          else {
            FUN_1408132f0(&uStack_48,iStack_40,0);
            func_0x0001443f7454(uStack_48,uVar6,lVar5 * 2);
          }
          lVar5 = FUN_1414e0510(*(undefined8 *)(lVar4 + 0xb0),&uStack_48,
                                *(undefined4 *)(lVar3 + 0x850));
          if (lVar5 != 0) {
            lVar5 = FUN_1414e04a0(*param_1);
            uVar2 = *(undefined1 *)(lVar5 + 0x178);
            uVar6 = FUN_140805450(&uStack_48,lVar3 + 0x858);
            FUN_1414ebb60(lVar4,*(undefined1 *)(*param_1 + 0x858),1,uVar6,uVar2);
            if (plStack_38 == (longlong *)0x0) {
              return;
            }
            goto LAB_141a01b08;
          }
        }
      }
      plVar7 = plVar7 + 1;
    } while (plVar7 != plVar1);
  }
  if (plStack_38 != (longlong *)0x0) {
LAB_141a01b08:
    FUN_141ca4720(plStack_38);
  }
  return;
}


