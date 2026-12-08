import { fakeAsync, tick } from '@angular/core/testing';
import { StatusType } from '../model/interface';
import { StatusMsg } from '../model/sweep_data/statusMsg';
import { StatusService } from './status.service';

function status(message: string, timeout_ms?: number, status_type = StatusType.Error): StatusMsg {
  return new StatusMsg({ status_type, message, time_stamp: 'now', timeout_ms });
}

describe('StatusService', () => {
  let service: StatusService;
  let messages: string[];

  beforeEach(() => {
    service = new StatusService();
    messages = [];
    service.status$.subscribe(entries => {
      messages = (entries ?? []).map(entry => entry.status.message);
    });
  });

  it('replaces active condition banners from each backend snapshot', () => {
    service.setConditions([status('invalid channel one'), status('invalid channel two')]);
    expect(messages).toEqual(['invalid channel one', 'invalid channel two']);

    service.setConditions([status('invalid channel two')]);
    expect(messages).toEqual(['invalid channel two']);

    service.setConditions([]);
    expect(messages).toEqual([]);
  });

  it('clears transient events without clearing active conditions', () => {
    service.setConditions([status('invalid channel', 0)]);
    service.add(status('save failed', 0));

    service.clear();

    expect(messages).toEqual(['invalid channel']);
  });

  it('expires a transient event without removing active conditions', fakeAsync(() => {
    service.setConditions([status('invalid channel', 0)]);
    service.add(status('operation complete', 10, StatusType.Info));

    tick(10);

    expect(messages).toEqual(['invalid channel']);
  }));
});
