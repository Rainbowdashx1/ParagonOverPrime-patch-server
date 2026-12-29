// Requested: 141537630
// Entry: 141537630
// End: 1415377da
// Status: ok

undefined8 * FUN_141537630(undefined8 param_1,undefined8 *param_2,undefined8 param_3)

{
  undefined8 *puVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  int iVar8;
  int iVar9;
  undefined8 *puVar10;
  longlong lVar11;
  int iStackX_1c;
  undefined8 *puStack_58;
  ulonglong uStack_50;
  longlong *plStack_48;
  int iStack_40;
  
  uVar5 = func_0x0001414a7540();
  FUN_1414a8090(uVar5,&plStack_48);
  puVar10 = (undefined8 *)0x0;
  puStack_58 = (undefined8 *)0x0;
  uStack_50 = 0;
  if (plStack_48 != plStack_48 + iStack_40) {
    iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
    plVar6 = plStack_48;
    do {
      lVar11 = *plVar6;
      if ((*(int *)(lVar11 + 8) == (int)param_3) && (*(int *)(lVar11 + 0xc) == iStackX_1c)) {
        if (&puStack_58 != (undefined8 **)(lVar11 + 0x18)) {
          uVar2 = *(uint *)(lVar11 + 0x20);
          puVar1 = *(undefined8 **)(lVar11 + 0x18);
          uStack_50 = (ulonglong)uVar2;
          if (uVar2 == 0) {
            uStack_50 = 0;
            uStack_50._0_4_ = 0;
          }
          else {
            FUN_140863300(&puStack_58,uVar2,0);
            puVar10 = puStack_58;
            func_0x0001443f7454(puStack_58,puVar1,(longlong)(int)uVar2 << 3);
          }
          if ((int)uStack_50 != 0) {
            if (1 < (int)uStack_50) {
              iVar8 = 0;
              iVar9 = (int)uStack_50 + -1;
              lVar11 = (longlong)iVar9;
              if (-1 < iVar9) {
                lVar7 = 0;
                do {
                  if (iVar9 + 1 < 1) {
                    iVar4 = 0;
                  }
                  else {
                    uVar2 = rand();
                    iVar3 = (int)((float)(uVar2 & 0x7fff) * (float)(iVar9 + 1) * 3.051851e-05);
                    iVar4 = iVar9;
                    if (iVar3 <= iVar9) {
                      iVar4 = iVar3;
                    }
                  }
                  iVar4 = iVar4 + iVar8;
                  if (iVar8 != iVar4) {
                    uVar5 = puVar10[lVar7];
                    puVar10[lVar7] = puVar10[iVar4];
                    puVar10[iVar4] = uVar5;
                  }
                  iVar8 = iVar8 + 1;
                  iVar9 = iVar9 + -1;
                  lVar7 = lVar7 + 1;
                } while (lVar7 <= lVar11);
              }
            }
            *param_2 = *puVar10;
            FUN_141ca4720(puVar10);
            goto LAB_1415376c7;
          }
        }
        break;
      }
      plVar6 = plVar6 + 1;
    } while (plVar6 != plStack_48 + iStack_40);
  }
  FUN_14152fe20(param_2,param_1,param_3);
  if (puVar10 != (undefined8 *)0x0) {
    FUN_141ca4720(puVar10);
  }
LAB_1415376c7:
  if (plStack_48 != (longlong *)0x0) {
    FUN_141ca4720();
  }
  return param_2;
}

