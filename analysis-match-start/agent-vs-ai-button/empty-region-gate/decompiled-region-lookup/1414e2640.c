// Entry: 1414e2640
// Requested addresses: 1414e2640
// Status: ok

undefined8 * FUN_1414e2640(undefined8 param_1,undefined8 *param_2,int param_3)

{
  ulonglong *puVar1;
  ulonglong *puVar2;
  longlong *plVar3;
  ulonglong uVar4;
  int iVar5;
  longlong lVar6;
  longlong *plVar7;
  ulonglong *puVar8;
  ulonglong *puVar9;
  longlong *plVar10;
  int iStackX_24;
  ulonglong *puStack_38;
  int iStack_30;
  
  lVar6 = func_0x0001414a7540();
  plVar3 = *(longlong **)(lVar6 + 0x5f8);
  if (plVar3 != (longlong *)0x0) {
    FUN_1435aa140(plVar3,&puStack_38);
    puVar1 = puStack_38 + iStack_30;
    puVar9 = puStack_38;
    if (puStack_38 != puVar1) {
      do {
        uVar4 = *puVar9;
        if ((plVar3[5] != 0) && (lVar6 = FUN_141b3ae00(), lVar6 != 0)) {
          if ((*(int *)(lVar6 + 0x38) <= *(int *)(plVar3[5] + 0x38)) &&
             (((*(longlong *)
                 (*(longlong *)(plVar3[5] + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8) ==
                lVar6 + 0x30 && (uVar4 != 0)) &&
              (plVar7 = (longlong *)(**(code **)(*plVar3 + 0x288))(plVar3),
              (int)plVar7[1] != *(int *)((longlong)plVar7 + 0x34))))) {
            iVar5 = func_0x000141d85800(uVar4 & 0xffffffff);
            iStackX_24 = (int)(uVar4 >> 0x20);
            plVar10 = plVar7 + 7;
            if ((longlong *)plVar7[8] != (longlong *)0x0) {
              plVar10 = (longlong *)plVar7[8];
            }
            iVar5 = *(int *)((longlong)plVar10 +
                            ((longlong)(int)plVar7[9] - 1U & (longlong)(iVar5 + iStackX_24)) * 4);
            if (iVar5 != -1) {
              do {
                puVar2 = (ulonglong *)(*plVar7 + (longlong)iVar5 * 0x18);
                if (*puVar2 == uVar4) {
                  puVar8 = puVar2 + 1;
                  if (puVar2 == (ulonglong *)0x0) {
                    puVar8 = (ulonglong *)0x0;
                  }
                  if (((puVar8 != (ulonglong *)0x0) && (uVar4 = *puVar8, uVar4 != 0)) &&
                     (*(int *)(uVar4 + 8) == param_3)) {
                    FUN_140805450(param_2,uVar4 + 0x20);
                    if (puStack_38 == (ulonglong *)0x0) {
                      return param_2;
                    }
                    FUN_141ca4720();
                    return param_2;
                  }
                  break;
                }
                iVar5 = (int)puVar2[2];
              } while (iVar5 != -1);
            }
          }
        }
        puVar9 = puVar9 + 1;
      } while (puVar9 != puVar1);
    }
    if (puStack_38 != (ulonglong *)0x0) {
      FUN_141ca4720(puStack_38);
    }
  }
  *param_2 = 0;
  param_2[1] = 0;
  *param_2 = 0;
  param_2[1] = 0;
  return param_2;
}


