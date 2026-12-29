// Entry: 143585030
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143585030(longlong *param_1,longlong *param_2,undefined8 param_3,undefined8 param_4)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong lVar3;
  undefined1 auVar4 [16];
  int iVar5;
  undefined8 *puVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined8 uStack_3c;
  undefined4 uStack_34;
  undefined1 auStack_30 [24];
  float fStack_18;
  float fStack_14;
  float fStack_10;
  float fStack_c;
  
  plVar1 = (longlong *)param_1[0x4a];
  if ((plVar1 != param_2) && (plVar1 != (longlong *)0x0)) {
    (**(code **)(*param_1 + 0x6f0))();
    plVar2 = (longlong *)param_1[0x4a];
    if (plVar2 != plVar1) {
      FUN_143ac8f00(param_1,plVar1);
      FUN_1411ad590(param_1 + 0x4e,plVar2);
    }
  }
  if (param_2 != (longlong *)0x0) {
    if (param_2[0x4b] != 0) {
      FUN_143595870();
    }
    (**(code **)(*param_2 + 0x6b8))(param_2,param_1);
    (**(code **)(*param_1 + 0x6b0))(param_1,param_2);
    lVar3 = *(longlong *)(param_1[0x4a] + 0x130);
    if (lVar3 == 0) {
      uVar7 = (undefined4)_DAT_146106d00;
      uVar8 = (undefined4)((ulonglong)_DAT_146106d00 >> 0x20);
      uStack_34 = _DAT_146106d08;
    }
    else {
      fStack_18 = *(float *)(lVar3 + 0x1c0);
      fStack_14 = *(float *)(lVar3 + 0x1c4);
      fStack_10 = *(float *)(lVar3 + 0x1c8);
      fStack_c = *(float *)(lVar3 + 0x1cc);
      auVar4._4_4_ = -(uint)(fStack_14 != *(float *)(lVar3 + 0x184));
      auVar4._0_4_ = -(uint)(fStack_18 != *(float *)(lVar3 + 0x180));
      auVar4._8_4_ = -(uint)(fStack_10 != *(float *)(lVar3 + 0x188));
      auVar4._12_4_ = -(uint)(fStack_c != *(float *)(lVar3 + 0x18c));
      iVar5 = movmskps((int)param_1[0x4a],auVar4);
      if (iVar5 != 0) {
        *(float *)(lVar3 + 0x180) = fStack_18;
        *(float *)(lVar3 + 0x184) = fStack_14;
        *(float *)(lVar3 + 0x188) = fStack_10;
        *(float *)(lVar3 + 0x18c) = fStack_c;
        puVar6 = (undefined8 *)FUN_141d09d00(&fStack_18,auStack_30);
        *(undefined8 *)(lVar3 + 400) = *puVar6;
        *(undefined4 *)(lVar3 + 0x198) = *(undefined4 *)(puVar6 + 1);
      }
      uVar7 = (undefined4)*(undefined8 *)(lVar3 + 400);
      uVar8 = (undefined4)((ulonglong)*(undefined8 *)(lVar3 + 400) >> 0x20);
      uStack_34 = *(undefined4 *)(lVar3 + 0x198);
    }
    uStack_3c = CONCAT44(uVar8,uVar7);
    (**(code **)(*param_1 + 0x688))(param_1,&uStack_3c,param_3,param_4,uStack_3c,uStack_34);
    (**(code **)(*(longlong *)param_1[0x4a] + 0x658))();
  }
  return;
}


