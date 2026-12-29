// Entry: 141b04120
// Requested addresses: 141b04180
// Status: ok

undefined8 FUN_141b04120(undefined8 param_1,longlong *param_2,longlong param_3,uint param_4)

{
  int iVar1;
  uint uVar2;
  ulonglong uVar3;
  longlong *plVar4;
  longlong *plVar5;
  int iVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  uint uStackX_20;
  
  uVar3 = (ulonglong)param_4;
  if (param_4 != 0) {
    plVar8 = (longlong *)(param_3 + 0x40);
    uStackX_20 = param_4;
    do {
      uVar2 = (uint)uVar3;
      if (param_2 != plVar8 + -8) {
        iVar6 = (int)plVar8[1];
        FUN_140813060(param_2 + 7,0,iVar6,4);
        plVar4 = plVar8 + -1;
        if ((longlong *)*plVar8 != (longlong *)0x0) {
          plVar4 = (longlong *)*plVar8;
        }
        plVar5 = param_2 + 7;
        if ((longlong *)param_2[8] != (longlong *)0x0) {
          plVar5 = (longlong *)param_2[8];
        }
        func_0x0001443f7454(plVar5,plVar4,(longlong)iVar6 << 2);
        *(int *)(param_2 + 9) = iVar6;
        iVar6 = (int)plVar8[-7];
        FUN_140b4b110(param_2,iVar6);
        iVar1 = (int)param_2[1] + iVar6;
        *(int *)(param_2 + 1) = iVar1;
        if (*(int *)((longlong)param_2 + 0xc) < iVar1) {
          FUN_140813470(param_2);
        }
        *(int *)(param_2 + 6) = (int)plVar8[-2];
        *(undefined4 *)((longlong)param_2 + 0x34) = *(undefined4 *)((longlong)plVar8 + -0xc);
        if (param_2 + 2 != plVar8 + -6) {
          FUN_1408155b0();
        }
        func_0x0001443f7454(*param_2,plVar8[-8],(longlong)iVar6 * 0x18);
        uVar2 = uStackX_20;
      }
      plVar4 = param_2 + 10;
      if (plVar4 != plVar8 + 2) {
        iVar6 = (int)param_2[0xb];
        if (iVar6 != 0) {
          puVar7 = (undefined8 *)(*plVar4 + 0x38);
          do {
            iVar1 = *(int *)(puVar7 + 1);
            plVar5 = (longlong *)*puVar7;
            if (iVar1 != 0) {
              do {
                if (*plVar5 != 0) {
                  FUN_141ca4720();
                }
                plVar5 = plVar5 + 2;
                iVar1 = iVar1 + -1;
              } while (iVar1 != 0);
              plVar5 = (longlong *)*puVar7;
            }
            if (plVar5 != (longlong *)0x0) {
              FUN_141ca4720(plVar5);
            }
            FUN_141434b80(puVar7 + -2);
            if (puVar7[-5] != 0) {
              FUN_141ca4720();
            }
            puVar7 = puVar7 + 9;
            iVar6 = iVar6 + -1;
          } while (iVar6 != 0);
        }
        FUN_14156d5c0(plVar4,plVar8[2],(int)plVar8[3],*(undefined4 *)((longlong)param_2 + 0x5c),0);
        uVar2 = uStackX_20;
      }
      plVar8 = plVar8 + 0xc;
      uStackX_20 = uVar2 - 1;
      uVar3 = (ulonglong)uStackX_20;
      param_2 = param_2 + 0xc;
    } while (uStackX_20 != 0);
  }
  return CONCAT71((int7)(uVar3 >> 8),1);
}


