// Load the application entry first to honor the existing WebSocketService/AppComponent cycle.
import '../../app.component';
import { MainSweepComponent } from './main-sweep.component';
import { CommonChanAttributes } from '../../model/chan_data/defaultChannel';
import { SweepChannel } from '../../model/chan_data/sweepChannel';
import { Device, DeviceType } from '../../model/device_data/device';
import { WebSocketService } from '../../websocket.service';
import { StatusService } from '../../services/status.service';

function sweepChannel(model: string): SweepChannel {
  return new SweepChannel({
    start_stop_channel: {
      common_chan_attributes: new CommonChanAttributes({
        uuid: 'sweep1',
        chan_name: 'sweep1',
        device_id: 'node[1].slot[1].smu[1]',
        device_model: model,
        source_function: { id: 'source', value: 'Voltage', range: ['Voltage'] },
        meas_function: { id: 'measure', value: 'Current', range: ['Current'] },
        source_range: { value: 'Auto', range: ['Auto'] },
        meas_range: { value: 'Auto', range: ['Auto'] },
        source_limiti: { id: 'limit', value: 1, unit: 'A' },
      }),
      start: { id: 'start', value: 0, unit: 'V' },
      stop: { id: 'stop', value: 1, unit: 'V' },
      style: { id: 'style', value: 'Linear', range: ['Linear'] },
      list: [],
    },
  });
}

function device(model: string, isValid: boolean): Device {
  return new Device({
    _id: 'node[1].slot[1].smu[1]',
    model,
    is_valid: isValid,
    in_use: true,
    node_id: 'node[1]',
    slot_id: 'slot[1]',
    chan_num: 1,
    device_type: DeviceType.Smu,
    fw_version: '',
  });
}

describe('MainSweepComponent', () => {
  let component: MainSweepComponent;

  beforeEach(async () => {
    const socket = jasmine.createSpyObj<WebSocketService>('socket', ['send']);
    component = new MainSweepComponent(socket, new StatusService());
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });

  it('requires a unique valid device matching the sweep channel address and model', () => {
    component.sweepChannels = [sweepChannel('MSMU60-2')];
    component.deviceList = [
      device('MSMU60-2', false),
      device('MSMU200-2', true),
    ];

    expect(component.hasValidSweepDevice()).toBeFalse();

    component.sweepChannels = [sweepChannel('MSMU200-2')];
    expect(component.hasValidSweepDevice()).toBeTrue();

    component.deviceList.push(device('MSMU200-2', true));
    expect(component.hasValidSweepDevice()).toBeFalse();
  });
});
