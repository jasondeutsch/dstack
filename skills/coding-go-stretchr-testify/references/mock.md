# Testify mocks

Use a fresh mock in each test or subtest that exercises an interaction contract. Write expectations for what the receiving boundary needs, such as a recipient and payload, and verify them at cleanup. Check whether a generated constructor already registers expectation verification.

## Define and verify an interface double

Embed `mock.Mock` and call `m.Called` from each mocked method. Read the configured return values in the same order and types as the method signature. When forwarding through a helper, use `MethodCalled` with the explicit method name. An interface assertion can catch signature drift when maintaining a hand-written double.

~~~go
type mockSender struct {
    mock.Mock
}

var _ NotificationSender = (*mockSender)(nil)

func (m *mockSender) Send(ctx context.Context, to string, message Message) error {
    return m.Called(ctx, to, message).Error(0)
}

func (m *mockSender) BatchSend(ctx context.Context, recipients []string, message Message) (int, error) {
    args := m.Called(ctx, recipients, message)
    return args.Int(0), args.Error(1)
}

func TestOrderService_Place_SendsConfirmation(t *testing.T) {
    sender := new(mockSender)
    t.Cleanup(func() { sender.AssertExpectations(t) })

    order := Order{BuyerEmail: "buyer@example.com"}
    sender.On("Send", mock.Anything, order.BuyerEmail, mock.MatchedBy(func(message Message) bool {
        return message.Subject == "Order confirmed"
    })).Return(nil).Once()

    err := NewOrderService(sender).Place(context.Background(), order)
    require.NoError(t, err)
}
~~~

For pointer or interface return values read through `args.Get`, handle a configured untyped `nil` before asserting its concrete type.

## Match only relevant arguments

| Matcher | Use |
| --- | --- |
| Exact value | Match the recipient, identifier, or other value the boundary must receive. |
| `mock.Anything` | Ignore inputs incidental to the test. For example, ignore the context in a delivery test; inspect it when propagation is part of the contract. |
| `mock.AnythingOfType("string")` | Match a type when the method accepts a broad interface and the type itself matters. A type check adds little when the method signature already enforces it. |
| `mock.MatchedBy(predicate)` | Check relevant fields of a composite argument. The predicate takes one argument of the expected type and returns a boolean. Guard nil pointers when the argument may be nil. |

Use `Run` to model a documented output-parameter side effect or to snapshot an argument at call time. Copy the fields the test checks, including mutable nested values as needed. Later call assertions can see the modified contents of a pointer passed earlier. For concurrent work, synchronize any captured state, wait for the worker to finish before verifying, and avoid fatal assertions from the mock callback.

## Model call counts and retry outcomes

Use `Once` or `Times(n)` when count is part of the behavior. Use `Maybe` only for an interaction the contract permits but does not require. `AssertExpectations` checks required expectations and their configured counts. It allows calls in any order by default. Where order matters, use an explicit ordering mechanism supported by the project's version, such as `mock.InOrder`.

For a retry contract, model the failure and success with separate expectations. Give each expectation a count so the first match is exhausted after one invocation. Check the application's final result and the number of attempts if the retry budget matters.

~~~go
sender.On("Send", mock.Anything, buyer, message).Return(transientErr).Once()
sender.On("Send", mock.Anything, buyer, message).Return(nil).Once()
~~~

Prefer separate fixtures when cases need different expectations. Use `Unset` only with static arguments. It can remove every matching handler, so check whether the removal also affects a general fallback.

## Choose the verification that fits

- `AssertExpectations(t)` checks registered expectations. Register it once per mock.
- `AssertCalled(t, "Send", ...)` checks for a call matching particular arguments. Use it when the matching call adds evidence beyond the required expectations.
- `AssertNotCalled(t, "Send", ...)` checks that no call matched those arguments. Use `AssertNumberOfCalls(t, "Send", 0)` when every call to the method is forbidden.
- `AssertNumberOfCalls(t, "Send", n)` checks the total across argument values. Use it when the total is meaningful, such as a retry limit.
